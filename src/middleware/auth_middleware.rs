use crate::routes::auth::signup::Claims;

use actix_web::{
    Error, HttpResponse,
    body::EitherBody,
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    web,
};

use futures::future::{LocalBoxFuture, Ready, ok};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde_json::json;
use std::task::{Context, Poll};

pub struct AuthMiddleware;

impl<S, B> Transform<S, ServiceRequest> for AuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;

    type Transform = AuthMiddlewareService<S>;

    type InitError = ();

    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(AuthMiddlewareService { service })
    }
}

pub struct AuthMiddlewareService<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for AuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;

    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(&self, ctx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        println!("Middleware executed before request");

        let jwt_secret = req
            .app_data::<web::Data<String>>()
            .expect("JWT secret not found")
            .clone();

        let token = req
            .headers()
            .get("Authorization")
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.strip_prefix("Bearer "))
            .map(|s| s.trim().to_string());

        if let Some(token) = token {
            let decoded = decode::<Claims>(
                &token,
                &DecodingKey::from_secret(jwt_secret.get_ref().as_bytes()),
                &Validation::new(Algorithm::HS256),
            );

            return match decoded {
                Ok(_token_data) => {
                    let fut = self.service.call(req);

                    Box::pin(async move {
                        let res = fut.await?;
                        Ok(res.map_into_left_body())
                    })
                }

                Err(_) => {
                    let (req, _) = req.into_parts();

                    Box::pin(async move {
                        Ok(ServiceResponse::new(
                            req,
                            HttpResponse::Unauthorized().json(json!({"error": "Invalid token"})),
                        )
                        .map_into_right_body())
                    })
                }
            };
        }

        let (req, _) = req.into_parts();

        Box::pin(async move {
            Ok(ServiceResponse::new(
                req,
                HttpResponse::Unauthorized().json(json!({"error": "Authorization header missing"})),
            )
            .map_into_right_body())
        })
    }
}

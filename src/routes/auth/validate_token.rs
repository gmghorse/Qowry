use crate::routes::auth::signup::Claims;
use actix_web::{HttpRequest, HttpResponse, Responder, get, web};
use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde_json::json;

#[get("/validate_token")]
pub async fn validate_token(req: HttpRequest, jwt_secret: web::Data<String>) -> impl Responder {
    let auth_header = req.headers().get("Authorization");

    let token = match auth_header {
        Some(header_value) => {
            let header_str = header_value.to_str().unwrap_or("");
            header_str.strip_prefix("Bearer ").unwrap_or("")
        }
        None => {
            return HttpResponse::Unauthorized()
                .json(json!({ "error": "Missing Authorization header."}));
        }
    };

    let decoded = decode::<Claims>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    );
    match decoded {
        Ok(token_data) => HttpResponse::Ok().json(json!({
            "message": "Token is valid",
            "user_id": token_data.claims.sub,
        })),
        Err(_) => HttpResponse::Unauthorized().json(json!({"message": "Invalid or expired token"})),
    }
}

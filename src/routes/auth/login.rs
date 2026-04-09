use crate::entities::users::{self, Entity as User};
use crate::helpers::validation::format_validation_errors;
use crate::routes::auth::signup::Claims;
use crate::services::auth_services::{IDType, check_for_data, generate_cookie};
use actix_web::{HttpResponse, Responder, post, web};
use bcrypt::verify;
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};
use serde_json::json;
use validator::Validate;

#[derive(Deserialize, Validate)]
struct LoginData {
    #[validate(email(message = "Email is invalid."))]
    email: String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters."))]
    password: String,
}

#[derive(Serialize)]
struct LoginResponse {
    message: String,
    token: String,
}

#[post("/login")]
pub async fn login_handler(
    db: web::Data<DatabaseConnection>,
    jwt_secret: web::Data<String>,
    payload: web::Json<LoginData>,
) -> impl Responder {
    if let Err(errors) = payload.validate() {
        let formatted = format_validation_errors(errors);
        return HttpResponse::Ok().json(formatted);
    }

    let email = &payload.email;
    let password = &payload.password;

    let email_available = check_for_data(&db, email, IDType::Email).await;

    match email_available {
        true => HttpResponse::Unauthorized().json(json!({
            "message": "Email does not exist!"
        })),
        false => {
            let result = User::find()
                .filter(users::Column::Email.eq(email))
                .one(db.get_ref())
                .await;

            let user = match result {
                Ok(Some(u)) => u,
                Ok(None) => {
                    return HttpResponse::Unauthorized().json(json!({
                        "message": "Email does not exist!"
                    }));
                }
                Err(_) => {
                    return HttpResponse::InternalServerError()
                        .json(json!({"message": "Internal server error"}));
                }
            };

            let stored_hash = user.password_hash;
            match verify(password, &stored_hash) {
                Ok(true) => {
                    let expiration = Utc::now()
                        .checked_add_signed(Duration::days(45))
                        .expect("there was an error")
                        .timestamp();
                    let claims = Claims {
                        sub: user.id.clone().to_string(),
                        exp: expiration as usize,
                    };
                    let token = encode(
                        &Header::new(Algorithm::HS256),
                        &claims,
                        &EncodingKey::from_secret(jwt_secret.as_bytes()),
                    )
                        .expect("Unable to encode claims");

                    let cookie = generate_cookie(token.clone(), 45).await;
                    HttpResponse::Ok().cookie(cookie).json(LoginResponse {
                        message: "Login successful".to_string(),
                        token,
                    })
                }
                Ok(false) | Err(_) => HttpResponse::Unauthorized().json(json!({
                    "message": "Password is incorrect!."
                })),
            }
        }
    }
}

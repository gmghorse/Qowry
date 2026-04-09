use crate::entities::{users::{self}, user_profiles::{self}};
use crate::helpers::validation::format_validation_errors;
use crate::services::auth_services::{IDType, check_for_data, generate_cookie};
use actix_web::{
    HttpResponse, Responder,
    post, web,
};
use bcrypt::{DEFAULT_COST, hash};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use sea_orm::{ActiveModelTrait, DatabaseConnection, Set, prelude::*};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;
use once_cell::sync::Lazy;
use regex::Regex;

static PHONE_REGEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^\+[1-9][0-9]{7,14}$").unwrap()
});

#[derive(Deserialize, Validate)]
struct SignupData {
    #[validate(length(min = 8, message = "Phone number must be at least 8 numbers."), regex(path = *PHONE_REGEX, message = "Invalid phone number format"
    ))]
    phone: String,
    #[validate(length(min = 1, message = "Firstname is required."))]
    firstname: String,
    #[validate(length(min = 1, message = "Surname is required."))]
    surname: String,
    #[validate(length(min = 8, message = "Password must be at least 8 characters."))]
    password: String,
    #[validate(email(message = "Invalid email format."))]
    email: String,
    #[validate(length(min = 3, message = "Country must be more than 3 characters."))]
    country: String,
}

#[derive(Serialize)]
pub struct SignupResponse {
    message: String,
    user: users::Model,
    user_profile: user_profiles::Model,
    token: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
}

#[post("/signup")]
pub async fn signup_handler(
    db: web::Data<DatabaseConnection>,
    jwt_secret: web::Data<String>,
    payload: web::Json<SignupData>,
) -> impl Responder {
    if let Err(errors) = payload.validate() {
        let formatted = format_validation_errors(errors);
        return HttpResponse::BadRequest().json(formatted);
    }

    let phone = &payload.phone;
    let first_name = &payload.firstname;
    let surname = &payload.surname;
    let email = &payload.email;
    let password = &payload.password;
    let country = &payload.country;
    let email_available = check_for_data(&db, email, IDType::Email).await;
    let phone_available = check_for_data(&db, phone, IDType::Phone).await;

    match email_available {
        true => {
            match phone_available {
                true => {
                    let hashed_password = hash(password.clone(), DEFAULT_COST).unwrap();
                    let user_id = Uuid::new_v4();
                    let new_user = users::ActiveModel {
                        id: Set(user_id.clone()),
                        email: Set(email.clone()),
                        password_hash: Set(hashed_password.clone()),
                        phone_number: Set(phone.clone()),
                        email_verified: Set(true),
                        phone_verified: Set(true),
                        account_status: Set("unverified".to_string()),
                        kyc_status: Set("unverified".to_string()),
                        updated_at: Set(Some(DateTimeWithTimeZone::from(Utc::now()))),
                        created_at: Set(Some(DateTimeWithTimeZone::from(Utc::now()))),
                        ..Default::default()
                    };

                    let new_user_profile = user_profiles::ActiveModel {
                        user_id: Set(user_id.clone()),
                        id: Set(user_id.clone()),
                        firstname: Set(first_name.clone()),
                        lastname: Set(surname.clone()),
                        country: Set(country.clone()),
                        profile_photo: Set(Some("".to_string())),
                        created_at: Set(DateTimeWithTimeZone::from(Utc::now())),
                        ..Default::default()
                    };

                    let response = match new_user.insert(db.get_ref()).await {
                        Ok(user) => {
                            let user_profile = new_user_profile.insert(db.get_ref()).await.expect("Failed to create user profile");
                            let expiration = Utc::now()
                                .checked_add_signed(Duration::days(45))
                                .expect("there was an error")
                                .timestamp();
                            let claims = Claims {
                                sub: user.id.clone().to_string(),
                                exp: expiration as usize,
                            };
                            let token = encode(
                                &Header::default(),
                                &claims,
                                &EncodingKey::from_secret(jwt_secret.as_bytes()),
                            )
                                .expect("Unable to encode claims");

                            let cookie = generate_cookie(token.clone(), 45).await;

                            HttpResponse::Ok().cookie(cookie).json(SignupResponse {
                                message: "Signup successful".to_string(),
                                user,
                                user_profile,
                                token,
                            })
                        }
                        Err(e) => {
                            println!("{}", e);
                            HttpResponse::InternalServerError().body("Failed to create user")
                        }
                    };
                    response
                }
                false => {
                    HttpResponse::Conflict().json(serde_json::json!({"error": "Phone number already exits"}))
                }
            }
        }

        false => {
            HttpResponse::Conflict().json(serde_json::json!({"error": "Email already exists"}))
        }
    }
}

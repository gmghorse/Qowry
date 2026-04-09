use crate::services::auth_services::{IDType, check_for_data as checkForEmail};
use actix_web::{HttpResponse, Responder, get, web};
use sea_orm::DatabaseConnection;
use serde::Serialize;

#[derive(Serialize)]
pub struct StatusResponse {
    pub is_available: bool,
}

#[get("/check_for_email/{email}")]
async fn check_for_email(
    db: web::Data<DatabaseConnection>,
    path: web::Path<String>,
) -> impl Responder {
    let email = path.into_inner();

    let is_available = checkForEmail(&db, &email, IDType::Email).await;
    HttpResponse::Ok().json(StatusResponse { is_available })
}

pub mod entities;
mod helpers;
mod middleware;
mod routes;
mod services;
use actix_cors::Cors;
use actix_web::{App, HttpResponse, HttpServer, error::JsonPayloadError, web};
use dotenvy::dotenv;
use sea_orm::Database;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    let port = env::var("APP_PORT")
        .unwrap_or_else(|_| String::from("6600"))
        .parse()
        .expect("App port must be a number");
    let jwt_secret = env::var("JWT_SECRET").expect("Jwt secret not provided");
    let jwt_secret = web::Data::new(jwt_secret);
    let db_url = env::var("DATABASE_URL").expect("Database url not provided");

    let db = Database::connect(db_url)
        .await
        .expect("Failed to connect to database");

    let state = web::Data::new(db);

    let json_config = web::JsonConfig::default().error_handler(|err: JsonPayloadError, _req| {
        let err_message = err.to_string();
        actix_web::error::InternalError::from_response(
            err,
            HttpResponse::BadRequest().json(serde_json::json!({
                "errors": { "body": err_message }
            })),
        )
            .into()
    });

    println!("starting server at http://localhost:6600");
    HttpServer::new(move || {
        App::new()
            .wrap(
                Cors::default()
                    .allow_any_origin() // allow your frontend
                    .allow_any_method()
                    .allow_any_header(),
            )
            .app_data(state.clone())
            .app_data(json_config.clone())
            .app_data(jwt_secret.clone())
            .configure(routes::init_routes)
    })
        .bind(("0.0.0.0", port))?
        .run()
        .await
}

/*
sea-orm-cli generate entity \
--database-url postgres://postgres:password@localhost:5432/flameup_db \
--output-dir src/entities \
--dry-run
 */

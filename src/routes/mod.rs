use actix_web::web;

pub mod auth;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    cfg.configure(auth::auth_config);
}

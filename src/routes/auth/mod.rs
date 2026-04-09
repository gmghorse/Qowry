use actix_web::web;

mod check_for_email;

mod login;
pub mod signup;
mod validate_token;

pub fn auth_config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .service(login::login_handler)
            .service(signup::signup_handler)
            .service(check_for_email::check_for_email)
            .service(validate_token::validate_token),
    );
}

// pub fn auth_config(cfg: &mut web::ServiceConfig) {
//     cfg.service(web::scope("/auth").route("/login", web::post().to(login::login_handler)).route("/signup", web::post().to(signup::signup_handler)));
// }

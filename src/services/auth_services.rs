use crate::entities::users::{self, Entity as User};
use actix_web::{web, cookie::{Cookie, SameSite, time}};
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};

#[derive(PartialEq)]
pub enum IDType {
    Email,
    Phone,
}

pub async fn check_for_data(
    db: &web::Data<DatabaseConnection>,
    id_string: &String,
    id_type: IDType,
) -> bool {
    let result = match id_type {
        IDType::Email => {
            User::find()
                .filter(users::Column::Email.eq(id_string))
                .one(db.get_ref())
                .await
        }
        IDType::Phone => {
            User::find().filter(users::Column::PhoneNumber.eq(id_string)).one(db.get_ref()).await
        }
    };

    result
        .map(|maybe_user| maybe_user.is_none())
        .unwrap_or_else(|err| {
            println!("Database error: {:?}", err);
            false
        })
}

pub async fn generate_cookie(token: String, max_age: u8) -> Cookie<'static> {
    Cookie::build("jwt", token).path("/").secure(true).http_only(true).same_site(SameSite::Lax).max_age(time::Duration::days(max_age as i64)).finish()
}

use laravel::container::singleton;
use laravel::model::create;

use crate::http::handlers::auth::Register;
use crate::models::User;

pub struct CreateUser;

#[singleton]
async fn create_user() -> laravel::Result<CreateUser> {
    Ok(CreateUser)
}

impl CreateUser {
    pub async fn handle(&self, attributes: Register) -> laravel::Result<User> {
        create!(User {
            name: &attributes.name,
            email: &attributes.email,
            password: &attributes.password,
        })
        .await
    }
}

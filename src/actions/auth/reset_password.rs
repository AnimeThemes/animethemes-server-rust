use async_graphql::InputObject;
use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::auth::User;

#[derive(InputObject, Validate)]
#[graphql(name = "ResetPasswordInput")]
pub struct ResetPasswordParams {
    #[validate(required, email)]
    pub email: String,

    #[graphql(secret)]
    #[validate(required, password, confirmed)]
    pub password: String,

    #[graphql(secret)]
    pub password_confirmation: String,

    #[graphql(secret)]
    #[validate(required)]
    pub token: String,
}

pub struct ResetPassword;

impl ResetPassword {
    pub async fn reset_password(passwords: &Passwords<User>, input: ResetPasswordParams) -> Result<User, AppError> {
        input.validate().await?;

        let user = passwords
            .reset(&input.email, &input.token, &Password::from(input.password))
            .await?;

        Ok(user)
    }
}

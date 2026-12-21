use async_graphql::InputObject;
use laravel::model::create;
use laravel::validation::{DatabaseRules, Rule, Rules, Validate};
use serde_json::json;

use crate::AppError;
use crate::models::auth::User;
use crate::rules::disposable::NotDisposableEmail;

#[derive(InputObject, Clone, Validate)]
#[graphql(name = "RegisterInput")]
pub struct RegisterParameters {
    #[validate(required, alpha_dash, max_length(35))]
    pub name: String,

    #[validate(required, max_length(255), email, NotDisposableEmail)]
    pub email: String,

    #[graphql(secret)]
    #[validate(required, password, confirmed)]
    pub password: String,

    #[graphql(secret)]
    pub password_confirmation: String,

    #[validate(accepted)]
    pub terms: bool,
}

pub struct Register;

impl Register {
    pub async fn register(input: RegisterParameters) -> Result<User, AppError> {
        input.validate().await?;

        Rules::new()
            .field("name", [Rule::unique(User::name).ignore_column(User::id.name())])
            .field("email", [Rule::unique(User::email).ignore_column(User::id.name())])
            .validate(
                json!({
                    "name": input.name,
                    "email": input.email,
                })
                .as_object()
                .unwrap(),
            )
            .await?;

        let user = create!(User {
            name: input.name,
            email: input.email,
            password: input.password,
        })
        .await?;

        Ok(user)
    }
}

use async_graphql::InputObject;
use laravel::time::Timestamp;
use laravel::validation::{DatabaseRules, Rule, Rules, Validate};
use serde_json::json;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::rules::disposable::NotDisposableEmail;

#[derive(InputObject, Clone, Validate)]
#[graphql(name = "UpdateUserInformationInput")]
pub struct UpdateUserInformationInput {
    #[validate(min_length(1), max_length(35), alpha_dash)]
    pub name: Option<String>,

    #[validate(min_length(1), max_length(255), email, NotDisposableEmail)]
    pub email: Option<String>,
}

pub struct UpdateUserInformation;

impl UpdateUserInformation {
    pub async fn update(_auth_user: User, mut user: User, input: UpdateUserInformationInput) -> Result<bool, AppError> {
        input.validate().await?;

        let name = input.name.filter(|v| v != &user.name);
        let email = input.email.filter(|v| v != &user.email);

        if name.is_none() && email.is_none() {
            return Ok(true);
        }

        let mut rules = Rules::new();

        if name.is_some() {
            rules = rules.field(
                "name",
                [Rule::unique(User::name).ignore(user.id).ignore_column(User::id.name())],
            );
        }

        if email.is_some() {
            rules = rules.field(
                "email",
                [Rule::unique(User::email).ignore(user.id).ignore_column(User::id.name())],
            );
        }

        rules
            .validate(
                json!({
                    "name": name,
                    "email": email,
                })
                .as_object()
                .unwrap(),
            )
            .await?;

        let tx = laravel::db::begin().await?;

        user.update()
            .when_some(name, |b, v| b.name(v))
            .when_some(email, |b, v| b.email(v).email_verified_at(None::<Timestamp>))
            .await?;

        tx.commit().await?;

        Ok(true)
    }
}

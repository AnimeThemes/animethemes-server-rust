use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::auth::User;
use crate::models::content::Entry;
use crate::models::user::Rating;

#[derive(InputObject, Validate)]
#[graphql(name = "RateEntryInput")]
pub struct RateEntryActionParameters {
    #[graphql(skip)]
    #[validate(exists(Entry::id))]
    pub entry_id: u64,

    #[graphql(skip)]
    #[validate(exists(User::id))]
    pub user_id: u64,

    /// The score to rate the entry with.
    pub score: Option<f32>,
}

pub struct RatingAction;

impl RatingAction {
    pub async fn rate_entry(input: RateEntryActionParameters) -> Result<Option<Rating>, AppError> {
        let condition = Rating::entry_id.eq(input.entry_id) & Rating::user_id.eq(input.user_id);

        match input.score {
            Some(score) => {
                let model = Rating::update_or_create(condition, Rating::create().score(score)).await?;

                Ok(Some(model))
            }
            None => {
                Rating::query().filter(condition).delete().await?;

                Ok(None)
            }
        }
    }

    pub async fn delete_all(user_id: u64) -> Result<(), AppError> {
        Rating::query().filter(Rating::user_id.eq(user_id)).delete().await?;

        Ok(())
    }
}

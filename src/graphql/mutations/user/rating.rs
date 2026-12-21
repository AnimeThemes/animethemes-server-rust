use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::Auth;

use crate::AppError;
use crate::actions::entities::user::rating::{RateEntryActionParameters, RatingAction};
use crate::graphql::types::user::rating::Rating;
use crate::models::auth::User;

#[derive(Default)]
pub struct RatingMutation;

#[Object]
impl RatingMutation {
    // Rate an entry for the authenticated user.
    async fn rate_entry(
        &self,
        ctx: &Context<'_>,
        entry_id: u64,
        input: RateEntryActionParameters,
    ) -> Result<Option<Rating>> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = RatingAction::rate_entry(RateEntryActionParameters {
            entry_id,
            score: input.score,
            user_id: user.id,
        })
        .await
        .extend()?;

        Ok(model.map(Into::into))
    }

    /// Clear the ratings for the authenticated user.
    async fn clear_ratings(&self, ctx: &Context<'_>) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        RatingAction::delete_all(user.id).await.extend()?;

        Ok(true)
    }
}

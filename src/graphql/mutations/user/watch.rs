use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::Auth;

use crate::AppError;
use crate::actions::entities::user::watch::{MarkAsWatchedAction, MarkAsWatchedActionParameters};
use crate::graphql::types::user::watchhistory::WatchHistory;
use crate::models::auth::User;

#[derive(Default)]
pub struct WatchMutation;

#[Object]
impl WatchMutation {
    /// Mark a video as watched for the authenticated user.
    async fn watch(&self, ctx: &Context<'_>, entry_id: u64, video_id: u64) -> Result<WatchHistory> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = MarkAsWatchedAction::create(MarkAsWatchedActionParameters {
            entry_id,
            video_id,
            user_id: user.id,
        })
        .await
        .extend()?;

        Ok(model.into())
    }

    /// Clear the watch history for the authenticated user.
    async fn clear_watch_history(&self, ctx: &Context<'_>) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        MarkAsWatchedAction::delete_all(user.id).await.extend()?;

        Ok(true)
    }
}

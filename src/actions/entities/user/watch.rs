use laravel::db;
use laravel::model::create;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::auth::User;
use crate::models::content::{Entry, Video};
use crate::models::user::WatchHistory;

#[derive(Validate)]
pub struct MarkAsWatchedActionParameters {
    #[validate(exists(Entry::id))]
    pub entry_id: u64,

    #[validate(exists(Video::id))]
    pub video_id: u64,

    #[validate(exists(User::id))]
    pub user_id: u64,
}

pub struct MarkAsWatchedAction;

impl MarkAsWatchedAction {
    pub async fn create(input: MarkAsWatchedActionParameters) -> Result<WatchHistory, AppError> {
        let transaction = db::begin().await?;

        WatchHistory::query()
            .filter(WatchHistory::entry_id.eq(input.entry_id))
            .filter(WatchHistory::video_id.eq(input.video_id))
            .filter(WatchHistory::user_id.eq(input.user_id))
            .delete()
            .await?;

        let model = create!(WatchHistory {
            entry_id: input.entry_id,
            video_id: input.video_id,
            user_id: input.user_id,
        })
        .await?;

        transaction.commit().await?;

        Ok(model)
    }

    pub async fn delete_all(user_id: u64) -> Result<(), AppError> {
        WatchHistory::query()
            .filter(WatchHistory::user_id.eq(user_id))
            .delete()
            .await?;

        Ok(())
    }
}

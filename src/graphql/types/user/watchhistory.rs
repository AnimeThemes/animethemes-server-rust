use async_graphql::{Context, Error, Object, Result};

use crate::AppError;
use crate::graphql::loaders::content::global::entry::EntryLoader;
use crate::graphql::loaders::content::global::video::VideoLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::entry::Entry;
use crate::graphql::types::content::video::Video;
use crate::models::user::WatchHistory as WatchHistoryModel;

/// Represents the watch history of the authenticated user.
pub struct WatchHistory {
    pub entry_id: u64,
    pub video_id: u64,
}

#[Object]
impl WatchHistory {
    async fn entry(&self, ctx: &Context<'_>) -> Result<Entry> {
        let loader = ctx.data_unchecked::<SharedDataLoader<EntryLoader>>();

        Ok(loader
            .load_one(self.entry_id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?
            .into())
    }

    async fn video(&self, ctx: &Context<'_>) -> Result<Video> {
        let loader = ctx.data_unchecked::<SharedDataLoader<VideoLoader>>();

        Ok(loader
            .load_one(self.video_id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?
            .into())
    }
}

impl From<WatchHistoryModel> for WatchHistory {
    fn from(model: WatchHistoryModel) -> Self {
        Self {
            entry_id: model.entry_id,
            video_id: model.video_id,
        }
    }
}

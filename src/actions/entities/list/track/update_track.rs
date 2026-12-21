use async_graphql::InputObject;
use laravel::db;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::SortableExt;
use crate::models::content::EntryVideo;
use crate::models::list::Track;

#[derive(InputObject, Validate)]
#[graphql(name = "UpdatePlaylistTrackInput")]
pub struct UpdateTrackActionParameters {
    #[validate(exists(EntryVideo::entry_id))]
    pub entry_id: Option<u64>,

    #[validate(exists(EntryVideo::video_id))]
    pub video_id: Option<u64>,

    #[validate(min_value(1))]
    pub position: Option<i64>,
}

pub struct UpdateTrackAction {}

impl UpdateTrackAction {
    pub async fn update(mut track: Track, input: UpdateTrackActionParameters) -> Result<Track, AppError> {
        input.validate().await?;

        let transaction = db::begin().await?;

        let mut update = track.update();

        if let Some(entry_id) = input.entry_id {
            update = update.entry_id(Some(entry_id));
        }

        if let Some(video_id) = input.video_id {
            update = update.video_id(Some(video_id));
        }

        update.await?;

        if let Some(position) = input.position {
            track = track.move_to(position).await?;
        }

        transaction.commit().await?;

        Ok(track)
    }
}

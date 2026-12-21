use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::models::content::{Entry, EntryVideo, Video};

#[derive(InputObject, Validate)]
#[graphql(name = "EntryVideoInput")]
pub struct EntryVideoInput {
    #[validate(exists(Entry::id))]
    pub entry_id: Option<u64>,

    #[validate(exists(Video::id))]
    pub video_id: Option<u64>,
}

pub struct SaveEntryVideoAction;

impl SaveEntryVideoAction {
    pub async fn save(id: Option<u64>, input: EntryVideoInput, _user: &User) -> Result<EntryVideo, AppError> {
        input.validate().await.map_err(AppError::from)?;

        let entryvideo = match id {
            Some(id) => EntryVideo::find(id).await?,
            None => None,
        };

        let values = EntryVideo::create()
            .when_some(input.entry_id, |b, v| b.entry_id(v))
            .when_some(input.video_id, |b, v| b.video_id(v));

        let model = match entryvideo {
            Some(entryvideo) => EntryVideo::update_or_create(EntryVideo::id.eq(entryvideo.id), values).await?,
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(entryvideo: EntryVideo, _user: &User) -> Result<(), AppError> {
        entryvideo.delete().await?;

        Ok(())
    }
}

use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::song::{SaveSongAction, SaveSongInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Song as SongModel;
use crate::policies::content::song::SongPolicy;

#[derive(Default)]
pub struct SongMutation;

#[Object]
impl SongMutation {
    async fn save_song(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSongInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveSongAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_song(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let song = SongModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(SongPolicy::delete, &song)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSongAction::delete(song, &user).await.extend()?;

        Ok(true)
    }
}

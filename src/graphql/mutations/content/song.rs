use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::song::{SaveSongAction, SaveSongInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Song as SongModel;
use crate::policies::content::song::SongPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct SongMutation;

#[Object]
impl SongMutation {
    #[graphql(visible = "is_development")]
    async fn save_song(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSongInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveSongAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_song(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let song = SongModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(SongPolicy::delete, &song).await?;

        SaveSongAction::delete(song, &user).await?;

        Ok(true)
    }
}

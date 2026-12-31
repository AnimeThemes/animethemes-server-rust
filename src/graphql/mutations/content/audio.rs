use async_graphql::{Context, Object, Upload};
use laravel::auth::Auth;

use crate::actions::entities::content::audio::{
    AudioAction, BackfillAudioInput, MAX_AUDIO_SIZE, MoveAudioInput, UploadAudioInput,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Audio as AudioModel;
use crate::{AppError, Result};

#[derive(Default)]
pub struct AudioMutation;

#[Object]
impl AudioMutation {
    #[graphql(visible = "is_development")]
    async fn upload_audio(&self, ctx: &Context<'_>, input: UploadAudioInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_AUDIO_SIZE).await?;

        let id = AudioAction::upload(file, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn move_audio(&self, ctx: &Context<'_>, id: u64, input: MoveAudioInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let audio = AudioModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        let id = AudioAction::move_to(audio, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn backfill_audio(&self, ctx: &Context<'_>, input: BackfillAudioInput) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        AudioAction::backfill(input, &user).await?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    async fn delete_audio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let audio = AudioModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        AudioAction::delete(audio, &user).await?;

        Ok(true)
    }
}

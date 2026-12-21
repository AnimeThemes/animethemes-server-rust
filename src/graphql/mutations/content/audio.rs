use async_graphql::{Context, Object, Result, ResultExt, Upload};
use laravel::auth::Auth;

use crate::AppError;
use crate::actions::entities::content::audio::{
    AudioAction, BackfillAudioInput, MAX_AUDIO_SIZE, MoveAudioInput, UploadAudioInput,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Audio as AudioModel;

#[derive(Default)]
pub struct AudioMutation;

#[Object]
impl AudioMutation {
    async fn upload_audio(&self, ctx: &Context<'_>, input: UploadAudioInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_AUDIO_SIZE)
            .await
            .extend()?;

        let id = AudioAction::upload(file, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn move_audio(&self, ctx: &Context<'_>, id: u64, input: MoveAudioInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let audio = AudioModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        let id = AudioAction::move_to(audio, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn backfill_audio(&self, ctx: &Context<'_>, input: BackfillAudioInput) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        AudioAction::backfill(input, &user).await.extend()?;

        Ok(true)
    }

    async fn delete_audio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let audio = AudioModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        AudioAction::delete(audio, &user).await.extend()?;

        Ok(true)
    }
}

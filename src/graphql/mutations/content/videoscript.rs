use async_graphql::{Context, Object, Result, ResultExt, Upload};
use laravel::auth::Auth;

use crate::AppError;
use crate::actions::entities::content::videoscript::{
    MAX_SCRIPT_SIZE, MoveScriptInput, UploadScriptInput, VideoScriptAction,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::VideoScript as VideoScriptModel;

#[derive(Default)]
pub struct VideoScriptMutation;

#[Object]
impl VideoScriptMutation {
    async fn upload_script(&self, ctx: &Context<'_>, input: UploadScriptInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_SCRIPT_SIZE)
            .await
            .extend()?;

        let id = VideoScriptAction::upload(file, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn move_script(&self, ctx: &Context<'_>, id: u64, input: MoveScriptInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let script = VideoScriptModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        let id = VideoScriptAction::move_to(script, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_script(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let script = VideoScriptModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        VideoScriptAction::delete(script, &user).await.extend()?;

        Ok(true)
    }
}

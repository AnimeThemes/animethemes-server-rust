use async_graphql::{Context, Object, Upload};
use laravel::auth::Auth;

use crate::actions::entities::content::videoscript::{
    MAX_SCRIPT_SIZE, MoveScriptInput, UploadScriptInput, VideoScriptAction,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::VideoScript as VideoScriptModel;
use crate::{AppError, Result};

#[derive(Default)]
pub struct VideoScriptMutation;

#[Object]
impl VideoScriptMutation {
    #[graphql(visible = "is_development")]
    async fn upload_script(&self, ctx: &Context<'_>, input: UploadScriptInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_SCRIPT_SIZE).await?;

        let id = VideoScriptAction::upload(file, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn move_script(&self, ctx: &Context<'_>, id: u64, input: MoveScriptInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let script = VideoScriptModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        let id = VideoScriptAction::move_to(script, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_script(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let script = VideoScriptModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        VideoScriptAction::delete(script, &user).await?;

        Ok(true)
    }
}

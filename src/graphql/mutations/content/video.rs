use async_graphql::{Context, Object, Upload};
use laravel::auth::Auth;

use crate::actions::entities::content::video::{
    MAX_VIDEO_SIZE, MoveVideoInput, UpdateVideoInput, UploadVideoInput, VideoAction,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Video as VideoModel;
use crate::{AppError, Result};

#[derive(Default)]
pub struct VideoMutation;

#[Object]
impl VideoMutation {
    #[graphql(visible = "is_development")]
    async fn upload_video(&self, ctx: &Context<'_>, input: UploadVideoInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_VIDEO_SIZE).await?;

        let id = VideoAction::upload(file, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn update_video(&self, ctx: &Context<'_>, id: u64, input: UpdateVideoInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let video = VideoModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        let id = VideoAction::update(video, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn move_video(&self, ctx: &Context<'_>, id: u64, input: MoveVideoInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let video = VideoModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        let id = VideoAction::move_to(video, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_video(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let video = VideoModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        VideoAction::delete(video, &user).await?;

        Ok(true)
    }
}

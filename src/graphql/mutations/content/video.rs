use async_graphql::{Context, Object, Result, ResultExt, Upload};
use laravel::auth::Auth;

use crate::AppError;
use crate::actions::entities::content::video::{
    MAX_VIDEO_SIZE, MoveVideoInput, UpdateVideoInput, UploadVideoInput, VideoAction,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Video as VideoModel;

#[derive(Default)]
pub struct VideoMutation;

#[Object]
impl VideoMutation {
    async fn upload_video(&self, ctx: &Context<'_>, input: UploadVideoInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_VIDEO_SIZE)
            .await
            .extend()?;

        let id = VideoAction::upload(file, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn update_video(&self, ctx: &Context<'_>, id: u64, input: UpdateVideoInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let video = VideoModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        let id = VideoAction::update(video, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn move_video(&self, ctx: &Context<'_>, id: u64, input: MoveVideoInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let video = VideoModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        let id = VideoAction::move_to(video, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_video(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let video = VideoModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        VideoAction::delete(video, &user).await.extend()?;

        Ok(true)
    }
}

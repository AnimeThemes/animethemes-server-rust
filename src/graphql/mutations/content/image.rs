use async_graphql::{Context, Object, Result, ResultExt, Upload};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::image::{
    MAX_IMAGE_SIZE, PublishImageSubmissionInput, ReorderImagesInput, UploadImageAction, UploadImageInput,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Image as ImageModel;
use crate::policies::content::image::ImagePolicy;

#[derive(Default)]
pub struct ImageMutation;

#[Object]
impl ImageMutation {
    async fn upload_image(&self, ctx: &Context<'_>, input: UploadImageInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_IMAGE_SIZE)
            .await
            .extend()?;

        let id = UploadImageAction::upload(file, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn publish_image_submission(
        &self,
        ctx: &Context<'_>,
        input: PublishImageSubmissionInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = UploadImageAction::publish(input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn reorder_images(&self, ctx: &Context<'_>, input: ReorderImagesInput) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        UploadImageAction::reorder(input, &user).await.extend()?;

        Ok(true)
    }

    async fn delete_image(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let image = ImageModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(ImagePolicy::delete, &image)
            .await
            .map_err(AppError::from)
            .extend()?;

        UploadImageAction::delete(image, &user).await.extend()?;

        Ok(true)
    }
}

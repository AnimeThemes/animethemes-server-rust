use async_graphql::{Context, Object, Upload};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::image::{
    MAX_IMAGE_SIZE, PublishImageSubmissionInput, ReorderImagesInput, UploadImageAction, UploadImageInput,
};
use crate::actions::storage::TemporaryFile;
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Image as ImageModel;
use crate::policies::content::image::ImagePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ImageMutation;

#[Object]
impl ImageMutation {
    #[graphql(visible = "is_development")]
    async fn upload_image(&self, ctx: &Context<'_>, input: UploadImageInput, file: Upload) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let file = TemporaryFile::receive(ctx, &file, "file", MAX_IMAGE_SIZE).await?;

        let id = UploadImageAction::upload(file, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn publish_image_submission(
        &self,
        ctx: &Context<'_>,
        input: PublishImageSubmissionInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = UploadImageAction::publish(input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn reorder_images(&self, ctx: &Context<'_>, input: ReorderImagesInput) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        UploadImageAction::reorder(input, &user).await?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    async fn delete_image(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let image = ImageModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(ImagePolicy::delete, &image).await?;

        UploadImageAction::delete(image, &user).await?;

        Ok(true)
    }
}

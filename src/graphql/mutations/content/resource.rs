use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::resource::{SaveResourceAction, SaveResourceInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Resource as ResourceModel;
use crate::policies::content::resource::ResourcePolicy;

#[derive(Default)]
pub struct ResourceMutation;

#[Object]
impl ResourceMutation {
    async fn save_resource(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveResourceInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveResourceAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_resource(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let resource = ResourceModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(ResourcePolicy::delete, &resource)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveResourceAction::delete(resource, &user).await.extend()?;

        Ok(true)
    }
}

use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::resource::{SaveResourceAction, SaveResourceInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Resource as ResourceModel;
use crate::policies::content::resource::ResourcePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ResourceMutation;

#[Object]
impl ResourceMutation {
    #[graphql(visible = "is_development")]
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
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveResourceAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_resource(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let resource = ResourceModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(ResourcePolicy::delete, &resource).await?;

        SaveResourceAction::delete(resource, &user).await?;

        Ok(true)
    }
}

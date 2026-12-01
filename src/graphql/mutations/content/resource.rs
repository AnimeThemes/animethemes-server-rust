use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::content::resource::{SaveResourceAction, SaveResourceInput};
use crate::entities::content::resource;
use crate::graphql::types::content::resource::ExternalResource;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::content::resource::ResourcePolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct ResourceMutation;

#[Object]
impl ResourceMutation {
    async fn save_resource(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveResourceInput,
    ) -> Result<ExternalResource> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                resource::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(resource) = &model {
            ResourcePolicy::check(Some(user), PolicyAction::Update, Some(resource))
                .authorize()
                .extend()?;
        } else {
            ResourcePolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let resource =
            SaveResourceAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
                .await
                .extend()?;

        Ok(resource.into())
    }

    async fn delete_resource(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let resource = resource::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        ResourcePolicy::check(Some(user), PolicyAction::Delete, Some(&resource))
            .authorize()
            .extend()?;

        SaveResourceAction::delete(ctx.data_unchecked::<AppContext>(), resource, &user)
            .await
            .extend()?;

        Ok(true)
    }
}

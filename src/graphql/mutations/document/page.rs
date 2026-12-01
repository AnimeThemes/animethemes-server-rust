use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::document::page::{SavePageAction, SavePageInput};
use crate::entities::auth::role;
use crate::entities::document::{page, page_roles};
use crate::graphql::types::document::page::Page;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::document::page::PagePolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct PageMutation;

#[Object]
impl PageMutation {
    async fn save_page(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SavePageInput,
    ) -> Result<Page> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                page::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        let roles: Vec<(page_roles::Model, role::Model)> = vec![];

        if let Some(page) = &model {
            PagePolicy::check(Some(user), PolicyAction::Update, Some((page, &roles)))
                .authorize()
                .extend()?;
        } else {
            PagePolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let page = SavePageAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
            .await
            .extend()?;

        Ok(page.into())
    }

    async fn delete_page(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let page = page::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        let roles: Vec<(page_roles::Model, role::Model)> = vec![];

        PagePolicy::check(Some(user), PolicyAction::Delete, Some((&page, &roles)))
            .authorize()
            .extend()?;

        SavePageAction::delete(ctx.data_unchecked::<AppContext>(), page, &user)
            .await
            .extend()?;

        Ok(true)
    }
}

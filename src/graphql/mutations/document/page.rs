use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::document::page::{SavePageAction, SavePageInput};
use crate::graphql::is_development;
use crate::graphql::types::document::page::Page;
use crate::models::auth::User;
use crate::models::document::Page as PageModel;
use crate::policies::document::page::PagePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct PageMutation;

#[Object]
impl PageMutation {
    #[graphql(visible = "is_development")]
    async fn save_page(&self, ctx: &Context<'_>, id: Option<u64>, input: SavePageInput) -> Result<Page> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let model = if let Some(id) = id {
            Some(PageModel::query().find(id).await?.ok_or(AppError::NotFound)?)
        } else {
            None
        };

        if let Some(page) = &model {
            user.authorize(PagePolicy::update, &page).await?;
        } else {
            user.authorize(PagePolicy::create, ()).await?;
        }

        let page = SavePageAction::save(model, input, &user).await?;

        Ok(page.into())
    }

    #[graphql(visible = "is_development")]
    async fn delete_page(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let page = PageModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(PagePolicy::delete, &page).await?;

        SavePageAction::delete(page, &user).await?;

        Ok(true)
    }
}

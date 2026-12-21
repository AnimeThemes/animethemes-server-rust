use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::document::page::{SavePageAction, SavePageInput};
use crate::graphql::types::document::page::Page;
use crate::models::auth::User;
use crate::models::document::Page as PageModel;
use crate::policies::document::page::PagePolicy;

#[derive(Default)]
pub struct PageMutation;

#[Object]
impl PageMutation {
    async fn save_page(&self, ctx: &Context<'_>, id: Option<u64>, input: SavePageInput) -> Result<Page> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(PageModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?)
        } else {
            None
        };

        if let Some(page) = &model {
            user.authorize(PagePolicy::update, &page)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(PagePolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let page = SavePageAction::save(model, input, &user).await.extend()?;

        Ok(page.into())
    }

    async fn delete_page(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let page = PageModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(PagePolicy::delete, &page)
            .await
            .map_err(AppError::from)
            .extend()?;

        SavePageAction::delete(page, &user).await.extend()?;

        Ok(true)
    }
}

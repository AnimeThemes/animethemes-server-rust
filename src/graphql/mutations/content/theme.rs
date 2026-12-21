use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::theme::{SaveThemeAction, SaveThemeInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Theme as ThemeModel;
use crate::policies::content::theme::ThemePolicy;

#[derive(Default)]
pub struct ThemeMutation;

#[Object]
impl ThemeMutation {
    async fn save_theme(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveThemeInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveThemeAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_theme(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let theme = ThemeModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(ThemePolicy::delete, &theme)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveThemeAction::delete(theme, &user).await.extend()?;

        Ok(true)
    }
}

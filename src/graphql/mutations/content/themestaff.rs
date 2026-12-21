use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::theme_staff::{SaveThemeStaffAction, SaveThemeStaffInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::ThemeStaff as ThemeStaffModel;
use crate::policies::content::themestaff::ThemeStaffPolicy;

#[derive(Default)]
pub struct ThemeStaffMutation;

#[Object]
impl ThemeStaffMutation {
    async fn save_theme_staff(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveThemeStaffInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveThemeStaffAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_theme_staff(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let staff = ThemeStaffModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(ThemeStaffPolicy::delete, &staff)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveThemeStaffAction::delete(staff, &user).await.extend()?;

        Ok(true)
    }
}

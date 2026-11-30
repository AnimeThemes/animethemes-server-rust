use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::content::themegroup::{SaveThemeGroupAction, SaveThemeGroupInput};
use crate::entities::content::themegroup;
use crate::graphql::types::content::themegroup::ThemeGroup;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::content::themegroup::ThemeGroupPolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct ThemeGroupMutation;

#[Object]
impl ThemeGroupMutation {
    async fn save_theme_group(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveThemeGroupInput,
    ) -> Result<ThemeGroup> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                themegroup::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(group) = &model {
            ThemeGroupPolicy::check(Some(user), PolicyAction::Update, Some(group))
                .authorize()
                .extend()?;
        } else {
            ThemeGroupPolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let group =
            SaveThemeGroupAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
                .await
                .extend()?;

        Ok(group.into())
    }

    async fn delete_theme_group(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let group = themegroup::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        ThemeGroupPolicy::check(Some(user), PolicyAction::Delete, Some(&group))
            .authorize()
            .extend()?;

        SaveThemeGroupAction::delete(ctx.data_unchecked::<AppContext>(), group, &user)
            .await
            .extend()?;

        Ok(true)
    }
}

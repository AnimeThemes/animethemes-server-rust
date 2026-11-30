use async_graphql::InputObject;
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::Validate;

use crate::actions::entities::{optional, optional_string};
use crate::entities::content::themegroup;
use crate::events::content::themegroup_created::ThemeGroupCreated;
use crate::events::content::themegroup_deleting::ThemeGroupDeleting;
use crate::events::content::themegroup_updated::ThemeGroupUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::validate_required_string;
use crate::{AppError, events};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeGroupInput")]
pub struct SaveThemeGroupInput {
    #[validate(length(
        min = 1,
        max = 192,
        message = "The name must be between 1 and 192 characters."
    ))]
    pub name: Option<String>,

    #[validate(length(
        min = 1,
        max = 15,
        message = "The slug must be between 1 and 15 characters."
    ))]
    pub slug: Option<String>,
}

pub struct SaveThemeGroupAction;

impl SaveThemeGroupAction {
    pub async fn save(
        ctx: &AppContext,
        group: Option<themegroup::Model>,
        input: SaveThemeGroupInput,
        user: &CurrentUser,
    ) -> Result<themegroup::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if group.is_none() {
            validate_required_string(
                &mut errors,
                "name",
                input.name.as_deref(),
                "The name is required.",
            );

            validate_required_string(
                &mut errors,
                "slug",
                input.slug.as_deref(),
                "The slug is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_group = group.as_ref().cloned();

        let group = themegroup::ActiveModel {
            id: optional(group.as_ref().map(|a| a.id)),
            name: optional_string(input.name),
            slug: optional_string(input.slug),
            ..Default::default()
        };

        let group = group.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_group) = old_group {
            events::dispatch(
                ctx,
                ThemeGroupUpdated {
                    old_group: old_group,
                    new_group: group.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                ThemeGroupCreated {
                    group: group.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(group)
    }

    pub async fn delete(
        ctx: &AppContext,
        group: themegroup::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            ThemeGroupDeleting {
                group: group.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        group.delete(&ctx.db).await?;

        Ok(())
    }
}

use async_graphql::{InputObject, MaybeUndefined};
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::Validate;

use crate::actions::entities::{nullable, optional, optional_string};
use crate::entities::document::page;
use crate::events::document::page_created::PageCreated;
use crate::events::document::page_deleting::PageDeleting;
use crate::events::document::page_updated::PageUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::validate_required_string;
use crate::{AppError, events};

#[derive(InputObject, Validate)]
#[graphql(name = "SavePageInput")]
pub struct SavePageInput {
    #[validate(length(
        min = 1,
        max = 255,
        message = "The name must be between 1 and 255 characters."
    ))]
    pub name: Option<String>,

    #[validate(length(
        min = 1,
        max = 255,
        message = "The slug must be between 1 and 255 characters."
    ))]
    pub slug: Option<String>,

    #[validate(length(
        min = 1,
        max = 65535,
        message = "The body must be between 1 and 65535 characters."
    ))]
    pub body: Option<String>,

    pub previous_id: MaybeUndefined<u64>,
    pub next_id: MaybeUndefined<u64>,
}

pub struct SavePageAction;

impl SavePageAction {
    pub async fn save(
        ctx: &AppContext,
        page: Option<page::Model>,
        input: SavePageInput,
        user: &CurrentUser,
    ) -> Result<page::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if page.is_none() {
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

            validate_required_string(
                &mut errors,
                "body",
                input.body.as_deref(),
                "The body is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_page = page.as_ref().cloned();

        let page = page::ActiveModel {
            id: optional(page.as_ref().map(|p| p.id)),
            name: optional_string(input.name),
            slug: optional_string(input.slug),
            body: optional_string(input.body),
            previous_id: nullable(input.previous_id),
            next_id: nullable(input.next_id),
            ..Default::default()
        };

        let page = page.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_page) = old_page {
            events::dispatch(
                ctx,
                PageUpdated {
                    old_page: old_page,
                    new_page: page.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                PageCreated {
                    page: page.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(page)
    }

    pub async fn delete(
        ctx: &AppContext,
        page: page::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            PageDeleting {
                page: page.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        page.delete(&ctx.db).await?;

        Ok(())
    }
}

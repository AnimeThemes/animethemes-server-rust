use async_graphql::InputObject;
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::Validate;

use crate::actions::entities::optional;
use crate::entities::content::anime_studios;
use crate::events::content::animestudio_created::AnimeStudioCreated;
use crate::events::content::animestudio_deleting::AnimeStudioDeleting;
use crate::events::content::animestudio_updated::AnimeStudioUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::validate_required_int;
use crate::{AppError, events};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeStudioInput")]
pub struct SaveAnimeStudioInput {
    pub anime_id: Option<u64>,
    pub studio_id: Option<u64>,
}

pub struct SaveAnimeStudioAction;

impl SaveAnimeStudioAction {
    pub async fn save(
        ctx: &AppContext,
        animestudio: Option<anime_studios::Model>,
        input: SaveAnimeStudioInput,
        user: &CurrentUser,
    ) -> Result<anime_studios::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if animestudio.is_none() {
            let anime_id = input.anime_id.map(|i| i as i32);
            validate_required_int(
                &mut errors,
                "animeId",
                anime_id.as_ref(),
                "The animeId is required.",
            );

            let studio_id = input.studio_id.map(|i| i as i32);
            validate_required_int(
                &mut errors,
                "studioId",
                studio_id.as_ref(),
                "The studioId is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_animestudio = animestudio.as_ref().cloned();

        let animestudio = anime_studios::ActiveModel {
            id: optional(animestudio.as_ref().map(|a| a.id)),
            anime_id: optional(input.anime_id),
            studio_id: optional(input.studio_id),
            ..Default::default()
        };

        let animestudio = animestudio.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_animestudio) = old_animestudio {
            events::dispatch(
                ctx,
                AnimeStudioUpdated {
                    old_animestudio: old_animestudio,
                    new_animestudio: animestudio.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                AnimeStudioCreated {
                    animestudio: animestudio.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(animestudio)
    }

    pub async fn delete(
        ctx: &AppContext,
        animestudio: anime_studios::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            AnimeStudioDeleting {
                animestudio: animestudio.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        animestudio.delete(&ctx.db).await?;

        Ok(())
    }
}

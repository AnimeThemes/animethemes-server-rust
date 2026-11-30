use async_graphql::InputObject;
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::Validate;

use crate::actions::entities::optional;
use crate::entities::content::anime_series;
use crate::events::content::animeseries_created::AnimeSeriesCreated;
use crate::events::content::animeseries_deleting::AnimeSeriesDeleting;
use crate::events::content::animeseries_updated::AnimeSeriesUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::validate_required_int;
use crate::{AppError, events};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeSeriesInput")]
pub struct SaveAnimeSeriesInput {
    pub anime_id: Option<u64>,
    pub series_id: Option<u64>,
}

pub struct SaveAnimeSeriesAction;

impl SaveAnimeSeriesAction {
    pub async fn save(
        ctx: &AppContext,
        animeseries: Option<anime_series::Model>,
        input: SaveAnimeSeriesInput,
        user: &CurrentUser,
    ) -> Result<anime_series::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if animeseries.is_none() {
            let anime_id = input.anime_id.map(|i| i as i32);
            validate_required_int(
                &mut errors,
                "animeId",
                anime_id.as_ref(),
                "The animeId is required.",
            );

            let series_id = input.series_id.map(|i| i as i32);
            validate_required_int(
                &mut errors,
                "seriesId",
                series_id.as_ref(),
                "The seriesId is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_animeseries = animeseries.as_ref().cloned();

        let animeseries = anime_series::ActiveModel {
            id: optional(animeseries.as_ref().map(|a| a.id)),
            anime_id: optional(input.anime_id),
            series_id: optional(input.series_id),
            ..Default::default()
        };

        let animeseries = animeseries.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_animeseries) = old_animeseries {
            events::dispatch(
                ctx,
                AnimeSeriesUpdated {
                    old_animeseries: old_animeseries,
                    new_animeseries: animeseries.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                AnimeSeriesCreated {
                    animeseries: animeseries.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(animeseries)
    }

    pub async fn delete(
        ctx: &AppContext,
        animeseries: anime_series::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            AnimeSeriesDeleting {
                animeseries: animeseries.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        animeseries.delete(&ctx.db).await?;

        Ok(())
    }
}

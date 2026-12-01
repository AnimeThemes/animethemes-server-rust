use async_graphql::{InputObject, MaybeUndefined, OneofObject};
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::{Validate, ValidationError};

use crate::actions::entities::{nullable_string, optional, optional_string};
use crate::entities::content::synonym;
use crate::events::content::synonym_created::SynonymCreated;
use crate::events::content::synonym_deleting::SynonymDeleting;
use crate::events::content::synonym_updated::SynonymUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::*;
use crate::{AppError, events};

#[derive(OneofObject, Copy, Clone)]
pub enum SynonymableType {
    Anime(u64),
    Artist(u64),
}

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSynonymInput")]
pub struct SaveSynonymInput {
    pub entity: Option<SynonymableType>,

    #[validate(length(
        min = 1,
        max = 255,
        message = "The text must be between 1 and 255 characters."
    ))]
    pub text: Option<String>,

    #[validate(custom(
        function = "string::validate_length::<1, 50>",
        message = "The language must be between 1 and 50 characters."
    ))]
    pub language: MaybeUndefined<String>,
}

pub struct SaveSynonymAction;

impl SaveSynonymAction {
    pub async fn save(
        ctx: &AppContext,
        synonym: Option<synonym::Model>,
        input: SaveSynonymInput,
        user: &CurrentUser,
    ) -> Result<synonym::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if synonym.is_none() {
            if input.entity.is_none() {
                errors.add(
                    "entity",
                    ValidationError::new("required").with_message("The entity is required.".into()),
                );
            }

            validate_required_string(
                &mut errors,
                "text",
                input.text.as_deref(),
                "The text is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_synonym = synonym.as_ref().cloned();

        let synonym = synonym::ActiveModel {
            id: optional(synonym.as_ref().map(|a| a.id)),
            synonymable_type: match &input.entity {
                Some(SynonymableType::Anime(_)) => optional(Some(synonym::SynonymableType::Anime)),
                Some(SynonymableType::Artist(_)) => {
                    optional(Some(synonym::SynonymableType::Artist))
                }
                _ => optional(None),
            },
            synonymable_id: match &input.entity {
                Some(SynonymableType::Anime(id)) => optional(Some(*id)),
                Some(SynonymableType::Artist(id)) => optional(Some(*id)),
                _ => optional(None),
            },
            text: optional_string(input.text),
            language: nullable_string(input.language),
            ..Default::default()
        };

        let synonym = synonym.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_synonym) = old_synonym {
            events::dispatch(
                ctx,
                SynonymUpdated {
                    old_synonym: old_synonym,
                    new_synonym: synonym.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                SynonymCreated {
                    synonym: synonym.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(synonym)
    }

    pub async fn delete(
        ctx: &AppContext,
        synonym: synonym::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            SynonymDeleting {
                synonym: synonym.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        synonym.delete(&ctx.db).await?;

        Ok(())
    }
}

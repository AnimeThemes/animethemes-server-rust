use async_graphql::{InputObject, MaybeUndefined, OneofObject};
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::{Validate, ValidationError};

use crate::actions::entities::{nullable, nullable_string, optional};
use crate::entities::content::resource;
use crate::enums::content::resourcesite::ResourceSite;
use crate::events::content::resource_created::ResourceCreated;
use crate::events::content::resource_deleting::ResourceDeleting;
use crate::events::content::resource_updated::ResourceUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::*;
use crate::{AppError, events};

#[derive(OneofObject, Copy, Clone)]
pub enum ResourceableType {
    Anime(u64),
    Artist(u64),
    Entry(u64),
    Song(u64),
    Studio(u64),
}

#[derive(InputObject, Validate)]
#[graphql(name = "SaveResourceInput")]
pub struct SaveResourceInput {
    pub entity: Option<ResourceableType>,

    pub external_id: MaybeUndefined<i32>,

    pub link: Option<String>,

    pub site: Option<ResourceSite>,

    #[validate(custom(
        function = "string::validate_length::<1, 50>",
        message = "The as must be between 1 and 50 characters."
    ))]
    pub r#as: MaybeUndefined<String>,
}

pub struct SaveResourceAction;

impl SaveResourceAction {
    pub async fn save(
        ctx: &AppContext,
        resource: Option<resource::Model>,
        input: SaveResourceInput,
        user: &CurrentUser,
    ) -> Result<resource::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if resource.is_none() {
            if input.entity.is_none() {
                errors.add(
                    "entity",
                    ValidationError::new("required").with_message("The entity is required.".into()),
                );
            }

            if input.site.is_none() {
                errors.add(
                    "site",
                    ValidationError::new("required").with_message("The site is required.".into()),
                );
            }

            validate_required_string(
                &mut errors,
                "link",
                input.link.as_deref(),
                "The link is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_resource = resource.as_ref().cloned();

        let resource = resource::ActiveModel {
            id: optional(resource.as_ref().map(|a| a.id)),
            resourceable_type: match &input.entity {
                Some(ResourceableType::Anime(_)) => {
                    optional(Some(resource::ResourceableType::Anime))
                }
                Some(ResourceableType::Artist(_)) => {
                    optional(Some(resource::ResourceableType::Artist))
                }
                Some(ResourceableType::Entry(_)) => {
                    optional(Some(resource::ResourceableType::Entry))
                }
                Some(ResourceableType::Song(_)) => optional(Some(resource::ResourceableType::Song)),
                Some(ResourceableType::Studio(_)) => {
                    optional(Some(resource::ResourceableType::Studio))
                }
                _ => optional(None),
            },
            resourceable_id: match &input.entity {
                Some(ResourceableType::Anime(id)) => optional(Some(*id)),
                Some(ResourceableType::Artist(id)) => optional(Some(*id)),
                Some(ResourceableType::Entry(id)) => optional(Some(*id)),
                Some(ResourceableType::Song(id)) => optional(Some(*id)),
                Some(ResourceableType::Studio(id)) => optional(Some(*id)),
                _ => optional(None),
            },
            site: optional(input.site),
            external_id: nullable(input.external_id),
            r#as: nullable_string(input.r#as),
            ..Default::default()
        };

        let resource = resource.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_resource) = old_resource {
            events::dispatch(
                ctx,
                ResourceUpdated {
                    old_resource: old_resource,
                    new_resource: resource.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                ResourceCreated {
                    resource: resource.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(resource)
    }

    pub async fn delete(
        ctx: &AppContext,
        resource: resource::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            ResourceDeleting {
                resource: resource.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        resource.delete(&ctx.db).await?;

        Ok(())
    }
}

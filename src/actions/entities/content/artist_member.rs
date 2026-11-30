use async_graphql::{InputObject, MaybeUndefined};
use loco_rs::app::AppContext;
use sea_orm::{ActiveModelTrait, ModelTrait, TryIntoModel};
use validator::Validate;

use crate::actions::entities::{nullable_string, optional};
use crate::entities::content::artist_members;
use crate::events::content::artistmember_created::ArtistMemberCreated;
use crate::events::content::artistmember_deleting::ArtistMemberDeleting;
use crate::events::content::artistmember_updated::ArtistMemberUpdated;
use crate::middlewares::current_user::CurrentUser;
use crate::rules::{validate_required_int, *};
use crate::{AppError, events};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveArtistMemberInput")]
pub struct SaveArtistMemberInput {
    pub artist_id: Option<u64>,
    pub member_id: Option<u64>,

    #[validate(custom(
        function = "string::validate_length::<1, 192>",
        message = "The alias must be between 1 and 192 characters."
    ))]
    pub alias: MaybeUndefined<String>,

    #[validate(custom(
        function = "string::validate_length::<1, 192>",
        message = "The as must be between 1 and 192 characters."
    ))]
    pub r#as: MaybeUndefined<String>,

    #[validate(custom(
        function = "string::validate_length::<1, 192>",
        message = "The notes must be between 1 and 192 characters."
    ))]
    pub notes: MaybeUndefined<String>,
}

pub struct SaveArtistMemberAction;

impl SaveArtistMemberAction {
    pub async fn save(
        ctx: &AppContext,
        artistmember: Option<artist_members::Model>,
        input: SaveArtistMemberInput,
        user: &CurrentUser,
    ) -> Result<artist_members::Model, AppError> {
        let mut errors = input.validate().err().unwrap_or_default();

        if artistmember.is_none() {
            let artist_id = input.artist_id.map(|i| i as i32);
            validate_required_int(
                &mut errors,
                "artistId",
                artist_id.as_ref(),
                "The artistId is required.",
            );

            let member_id = input.member_id.map(|i| i as i32);
            validate_required_int(
                &mut errors,
                "memberId",
                member_id.as_ref(),
                "The memberId is required.",
            );
        }

        if !errors.is_empty() {
            return Err(AppError::Validation(errors));
        }

        let old_artistmember = artistmember.as_ref().cloned();

        let artistmember = artist_members::ActiveModel {
            id: optional(artistmember.as_ref().map(|a| a.id)),
            artist_id: optional(input.artist_id),
            member_id: optional(input.member_id),
            alias: nullable_string(input.alias),
            r#as: nullable_string(input.r#as),
            notes: nullable_string(input.notes),
            ..Default::default()
        };

        let artistmember = artistmember.save(&ctx.db).await?.try_into_model()?;

        if let Some(old_artistmember) = old_artistmember {
            events::dispatch(
                ctx,
                ArtistMemberUpdated {
                    old_artistmember: old_artistmember,
                    new_artistmember: artistmember.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        } else {
            events::dispatch(
                ctx,
                ArtistMemberCreated {
                    artistmember: artistmember.clone(),
                    user: Some(user.clone()),
                },
            )
            .await;
        }

        Ok(artistmember)
    }

    pub async fn delete(
        ctx: &AppContext,
        artistmember: artist_members::Model,
        user: &CurrentUser,
    ) -> Result<(), AppError> {
        events::dispatch(
            ctx,
            ArtistMemberDeleting {
                artistmember: artistmember.clone(),
                user: Some(user.clone()),
            },
        )
        .await;

        artistmember.delete(&ctx.db).await?;

        Ok(())
    }
}

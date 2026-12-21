use async_graphql::{Context, Object, Result, SimpleObject};
use laravel::auth::{Auth, Authorizable};
use laravel::feature;

use crate::models::auth::{Roles, User};
use crate::policies::has_any_role;
use crate::policies::list::playlist::PlaylistPolicy;
use crate::policies::user::submission::SubmissionPolicy;
use crate::{AppError, features};

#[derive(SimpleObject)]
pub struct PermissionsResult {
    /// Whether the permission check was successful.
    pub allow: bool,
    /// The reason for the permission check failure, if any.
    pub reason: Option<String>,
}

pub struct Permissions;

#[Object]
impl Permissions {
    async fn can_revalidate_pages(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(false);
        };

        Ok(has_any_role(&user.roles, &[Roles::Admin]))
    }

    async fn can_create_playlist(&self, ctx: &Context<'_>) -> Result<PermissionsResult> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(PermissionsResult {
                allow: false,
                reason: Some(AppError::Unauthenticated.to_string()),
            });
        };

        match user.authorize(PlaylistPolicy::create, ()).await {
            Ok(_) => Ok(PermissionsResult {
                allow: true,
                reason: None,
            }),
            Err(err) => Ok(PermissionsResult {
                allow: false,
                reason: Some(err.to_string()),
            }),
        }
    }

    async fn can_create_submission(&self, ctx: &Context<'_>) -> Result<PermissionsResult> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(PermissionsResult {
                allow: false,
                reason: Some(AppError::Unauthenticated.to_string()),
            });
        };

        if !feature::active(features::allow_submissions).await? {
            return Ok(PermissionsResult {
                allow: false,
                reason: Some("Submissions are currently closed.".to_string()),
            });
        }

        if !user.can(SubmissionPolicy::create, ()).await? {
            return Ok(PermissionsResult {
                allow: false,
                reason: Some("You must be verified to make a submission.".to_string()),
            });
        }

        Ok(PermissionsResult {
            allow: true,
            reason: None,
        })
    }

    async fn can_delete_content(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(false);
        };

        Ok(has_any_role(&user.roles, &[Roles::Admin]))
    }

    async fn is_moderator(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(false);
        };

        Ok(has_any_role(
            &user.roles,
            &[Roles::Admin, Roles::Encoder, Roles::ContentModerator],
        ))
    }
}

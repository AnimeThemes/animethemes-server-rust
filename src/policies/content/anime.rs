use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::models::auth::{Roles, User};
use crate::models::content::{Anime, Series, Studio};
use crate::policies::has_any_role;

pub struct AnimePolicy;

#[policy]
impl AnimePolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub async fn view_any_moderator_notes(user: Option<&User>) -> laravel::Result<Access> {
        if let Some(user) = user {
            if user
                .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
                .await?
            {
                return Ok(Access::allow());
            }
        }

        Ok(Access::deny_with_status(403))
    }

    pub fn view(_user: Option<&User>, _anime: &Anime) -> Access {
        Access::allow()
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_with_status(403))
    }

    pub async fn update(user: &User, _anime: &Anime) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _anime: &Anime) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn attach_series(user: &User) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn update_series(user: &User, _anime: &Anime, _series: &Series) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn detach_series(user: &User, _anime: &Anime, _series: &Series) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn attach_studio(user: &User) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn update_studio(user: &User, _anime: &Anime, _studio: &Studio) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn detach_studio(user: &User, _anime: &Anime, _studio: &Studio) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

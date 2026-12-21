use laravel::auth::{Access, policy};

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

    pub fn view_any_moderator_notes(user: Option<&User>) -> Access {
        if let Some(user) = user {
            if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
                return Access::allow();
            }
        }

        Access::deny_with_status(403)
    }

    pub fn view(_user: Option<&User>, _anime: &Anime) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _anime: &Anime) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _anime: &Anime) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn attach_series(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn update_series(user: &User, _anime: &Anime, _series: &Series) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn detach_series(user: &User, _anime: &Anime, _series: &Series) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn attach_studio(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn update_studio(user: &User, _anime: &Anime, _studio: &Studio) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn detach_studio(user: &User, _anime: &Anime, _studio: &Studio) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

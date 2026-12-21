use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::models::auth::{Roles, Sanctions, User};
use crate::models::user::Favorite;
use crate::policies::get_sanction;

pub struct FavoritePolicy;

#[policy]
impl FavoritePolicy {
    fn before(user: &User, ability: &str) -> Option<bool> {
        if matches!(
            ability,
            "create" | "update" | "delete" | "update_favorites" | "delete_favorites"
        ) {
            if get_sanction(&user.sanctions, &[Sanctions::FavoriteManagement]).is_some() {
                return Some(false);
            }
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(user: Option<&User>, favorite: &Favorite) -> Access {
        if let Some(user) = user
            && favorite.user_id == user.id
        {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Verified]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny("Please verify your email to favorite an entity"))
    }

    pub async fn update(user: &User, favorite: &Favorite) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Verified]).await? && favorite.user_id == user.id {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, favorite: &Favorite) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Verified]).await? && favorite.user_id == user.id {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn update_favorites(user: &User, owner: &User) -> laravel::Result<Access> {
        if user.id == owner.id && user.has_any_role([Roles::Verified]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete_favorites(user: &User, owner: &User) -> laravel::Result<Access> {
        if user.id == owner.id && user.has_any_role([Roles::Verified]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

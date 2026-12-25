use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, Sanctions, User};
use crate::models::user::Favorite;
use crate::policies::{get_sanction, has_any_role};

pub struct FavoritePolicy;

#[policy]
impl FavoritePolicy {
    fn before(user: &User, ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }
        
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

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Verified]) {
            return Access::allow();
        }

        Access::deny("Please verify your email to favorite an entity")
    }

    pub fn update(user: &User, favorite: &Favorite) -> Access {
        if has_any_role(&user.roles, &[Roles::Verified]) && favorite.user_id == user.id {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, favorite: &Favorite) -> Access {
        if has_any_role(&user.roles, &[Roles::Verified]) && favorite.user_id == user.id {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn update_favorites(user: &User, owner: &User) -> Access {
        if user.id == owner.id && has_any_role(&user.roles, &[Roles::Verified]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete_favorites(user: &User, owner: &User) -> Access {
        if user.id == owner.id && has_any_role(&user.roles, &[Roles::Verified]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

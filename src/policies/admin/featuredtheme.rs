use laravel::auth::{Access, policy};
use laravel::time::Dates;

use crate::models::admin::FeaturedTheme;
use crate::models::auth::{Roles, User};
use crate::policies::has_any_role;

pub struct FeaturedThemePolicy;

#[policy]
impl FeaturedThemePolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, featuredtheme: &FeaturedTheme) -> Access {
        if featuredtheme.start_at.is_future() {
            return Access::deny_as_not_found();
        }

        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _featuredtheme: &FeaturedTheme) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _featuredtheme: &FeaturedTheme) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::models::content::Series;
use crate::policies::has_any_role;

pub struct SeriesPolicy;

#[policy]
impl SeriesPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _series: &Series) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _series: &Series) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _series: &Series) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

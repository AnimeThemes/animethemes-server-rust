use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::models::content::Video;
use crate::policies::has_any_role;

pub struct VideoPolicy;

#[policy]
impl VideoPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _video: &Video) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _video: &Video) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _video: &Video) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

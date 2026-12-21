use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::models::document::Page;
use crate::policies::has_any_role;

pub struct PagePolicy;

#[policy]
impl PagePolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(user: Option<&User>, _page: &Page) -> Access {
        Access::allow()
    }

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, _page: &Page) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _page: &Page) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

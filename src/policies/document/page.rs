use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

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

    pub async fn view(user: Option<&User>, _page: &Page) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_with_status(403))
    }

    pub async fn update(user: &User, _page: &Page) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _page: &Page) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

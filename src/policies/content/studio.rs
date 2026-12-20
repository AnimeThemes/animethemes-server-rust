use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::models::auth::{Roles, User};
use crate::models::content::Studio;
use crate::policies::has_any_role;

pub struct StudioPolicy;

#[policy]
impl StudioPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _studio: &Studio) -> Access {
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

    pub async fn update(user: &User, _studio: &Studio) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _studio: &Studio) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

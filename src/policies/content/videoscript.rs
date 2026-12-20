use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::models::auth::{Roles, User};
use crate::models::content::VideoScript;
use crate::policies::has_any_role;

pub struct VideoScriptPolicy;

#[policy]
impl VideoScriptPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub async fn update(user: &User, _script: &VideoScript) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin, Roles::Encoder]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _script: &VideoScript) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin, Roles::Encoder]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

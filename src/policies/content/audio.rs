use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::models::content::Audio;
use crate::policies::has_any_role;

pub struct AudioPolicy;

#[policy]
impl AudioPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn update(user: &User, _audio: &Audio) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn delete(user: &User, _audio: &Audio) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

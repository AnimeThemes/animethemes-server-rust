use laravel::auth::{Access, policy};

use crate::models::auth::{Roles, User};
use crate::policies::has_any_role;

pub struct ProfilePolicy;

#[policy]
impl ProfilePolicy {
    pub fn view_lists(user: &User, owner: &User) -> Access {
        if user.id == owner.id {
            return Access::allow();
        }

        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }
}

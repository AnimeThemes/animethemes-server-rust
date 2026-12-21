use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::models::auth::{Roles, User};
use crate::models::content::SongStaff;
use crate::policies::has_any_role;

pub struct SongStaffPolicy;

#[policy]
impl SongStaffPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _staff: &SongStaff) -> Access {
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

    pub async fn update(user: &User, _staff: &SongStaff) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _staff: &SongStaff) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

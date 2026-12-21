use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::models::auth::{Roles, User};
use crate::models::content::{Entry, EntryVideo};
use crate::policies::has_any_role;

pub struct EntryPolicy;

#[policy]
impl EntryPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, _entry: &Entry) -> Access {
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

    pub async fn update(user: &User, _entry: &Entry) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _entry: &Entry) -> laravel::Result<Access> {
        if user
            .has_any_role([Roles::Admin, Roles::Encoder, Roles::ContentModerator])
            .await?
        {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn attach_video(user: &User) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin, Roles::Encoder]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn detach_video(user: &User, _pivot: &EntryVideo) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin, Roles::Encoder]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

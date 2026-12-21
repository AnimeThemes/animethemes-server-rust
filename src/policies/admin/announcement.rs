use laravel::auth::{Access, policy};
use laravel::time::Dates;
use spatie_permission::HasRoles;

use crate::models::admin::Announcement;
use crate::models::auth::{Roles, User};
use crate::policies::has_any_role;

pub struct AnnouncementPolicy;

#[policy]
impl AnnouncementPolicy {
    fn before(user: &User, _ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        None
    }

    pub fn view_any(_user: Option<&User>) -> Access {
        Access::allow()
    }

    pub fn view(_user: Option<&User>, announcement: &Announcement) -> Access {
        if let Some(start_at) = &announcement.start_at {
            if start_at.is_future() {
                return Access::deny_as_not_found();
            }
        }

        if let Some(end_at) = &announcement.end_at {
            if end_at.is_past() {
                return Access::deny_as_not_found();
            }
        }

        Access::allow()
    }

    pub async fn create(user: &User) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_with_status(403))
    }

    pub async fn update(user: &User, _announcement: &Announcement) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, _announcement: &Announcement) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Admin]).await? {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

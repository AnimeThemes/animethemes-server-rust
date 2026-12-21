use laravel::auth::{Access, policy};
use spatie_permission::HasRoles;

use crate::enums::list::PlaylistVisibility;
use crate::models::auth::{Roles, Sanctions, User};
use crate::models::list::Playlist;
use crate::policies::{get_sanction, has_any_role};

pub struct PlaylistTrackPolicy;

#[policy]
impl PlaylistTrackPolicy {
    fn before(user: &User, ability: &str) -> Option<bool> {
        if has_any_role(&user.roles, &[Roles::Admin]) {
            return Some(true);
        }

        if matches!(ability, "create" | "update" | "delete") {
            if get_sanction(&user.sanctions, &[Sanctions::PlaylistManagement]).is_some() {
                return Some(false);
            }
        }

        None
    }

    pub fn view_any(user: Option<&User>, playlist: &Playlist) -> Access {
        if playlist.visibility == PlaylistVisibility::Public || playlist.visibility == PlaylistVisibility::Unlisted {
            return Access::allow();
        }

        if let Some(user) = user
            && playlist.user_id == user.id
        {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn view(user: Option<&User>, playlist: &Playlist) -> Access {
        if playlist.visibility == PlaylistVisibility::Public || playlist.visibility == PlaylistVisibility::Unlisted {
            return Access::allow();
        }

        if let Some(user) = user
            && playlist.user_id == user.id
        {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub async fn create(user: &User, playlist: &Playlist) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Verified]).await? && playlist.user_id == user.id {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn update(user: &User, playlist: &Playlist) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Verified]).await? && playlist.user_id == user.id {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }

    pub async fn delete(user: &User, playlist: &Playlist) -> laravel::Result<Access> {
        if user.has_any_role([Roles::Verified]).await? && playlist.user_id == user.id {
            return Ok(Access::allow());
        }

        Ok(Access::deny_as_not_found())
    }
}

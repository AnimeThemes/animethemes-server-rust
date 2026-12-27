use laravel::model::{BelongsToMany, Joined};
use laravel::time::Dates;

use crate::models::auth::{Role, Roles, Sanction, Sanctions, UserRolePivot, UserSanctionPivot};

pub mod admin;
pub mod content;
pub mod document;
pub mod list;
pub mod user;

pub fn has_any_role(user_roles: &BelongsToMany<Role, UserRolePivot>, roles: &[Roles]) -> bool {
    user_roles
        .iter()
        .any(|role| role.name.parse::<Roles>().is_ok_and(|parsed| roles.contains(&parsed)))
}

pub fn get_sanction<'a>(
    user_sanctions: &'a BelongsToMany<Sanction, UserSanctionPivot>,
    sanctions: &[Sanctions],
) -> Option<&'a Joined<Sanction, UserSanctionPivot>> {
    user_sanctions.iter().find(|sanction| {
        let active = sanction.join.expires_at.is_none_or(|expires_at| expires_at.is_future());

        active
            && sanction
                .name
                .parse::<Sanctions>()
                .is_ok_and(|parsed| sanctions.contains(&parsed))
    })
}

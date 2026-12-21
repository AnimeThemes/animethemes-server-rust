use laravel::model::{BelongsTo, join_row, model};
use laravel::time::Timestamp;

use crate::models::auth::User;
use crate::models::auth::role::Role;

#[model(table = "user_roles")]
pub struct UserRole {
    #[key]
    pub role_id: i64,
    //#[key]
    pub user_id: u64,

    // For the PHP project compatibility.
    pub model_type: String,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,

    #[belongs_to(foreign_key = "role_id")]
    pub role: BelongsTo<Role>,
}

#[join_row(table = "user_roles")]
pub struct UserRolePivot {
    pub role_id: u64,
    pub user_id: u64,
    #[default]
    pub created_at: Timestamp,
}

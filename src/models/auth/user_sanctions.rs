use laravel::db::Condition;
use laravel::model::{BelongsTo, join_row, model};
use laravel::time::{Dates, Timestamp};

use crate::models::auth::{Sanction, User};

#[model(table = "user_sanctions")]
pub struct UserSanction {
    #[key]
    pub id: u64,
    pub sanction_id: Option<u64>,
    pub user_id: Option<u64>,
    pub moderator_id: Option<u64>,
    pub expires_at: Option<Timestamp>,
    pub reason: Option<String>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<Option<User>>,

    #[belongs_to(foreign_key = "moderator_id")]
    pub moderator: BelongsTo<Option<User>>,

    #[belongs_to(foreign_key = "sanction_id")]
    pub sanction: BelongsTo<Option<Sanction>>,
}

impl UserSanction {
    pub fn current_sanctions() -> Condition {
        UserSanction::expires_at.is_null() | UserSanction::expires_at.is_future()
    }

    pub fn get_forbidden_message(&self) -> String {
        match &self.expires_at {
            Some(expires_at) => {
                format!("until {}", expires_at.format("%Y-%m-%d %H:%M:%S UTC"))
            }
            None => "permanently".to_string(),
        }
    }
}

#[join_row(table = "user_sanctions")]
pub struct UserSanctionPivot {
    pub sanction_id: u64,
    pub user_id: u64,
    pub moderator_id: Option<u64>,
    pub expires_at: Option<Timestamp>,
    pub reason: Option<String>,
    #[default]
    pub created_at: Timestamp,
}

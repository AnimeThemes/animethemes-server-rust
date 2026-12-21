use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::auth::User;
use crate::models::content::Entry;

#[model(table = "ratings")]
pub struct Rating {
    #[key]
    pub id: u64,
    pub entry_id: u64,
    pub user_id: u64,
    pub score: f32,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "entry_id")]
    pub entry: BelongsTo<Entry>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

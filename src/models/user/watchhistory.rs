use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::auth::User;
use crate::models::content::{Entry, Video};

#[model(table = "watch_history")]
pub struct WatchHistory {
    #[key]
    pub id: u64,
    pub entry_id: u64,
    pub video_id: u64,
    pub user_id: u64,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "entry_id")]
    pub entry: BelongsTo<Entry>,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Video>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

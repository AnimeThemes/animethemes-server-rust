use laravel::db::Condition;
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::auth::User;
use crate::models::content::{Entry, Video};

#[model(table = "featured_themes")]
pub struct FeaturedTheme {
    #[key]
    #[column("featured_theme_id")]
    pub id: u64,
    pub start_at: Timestamp,
    pub end_at: Timestamp,
    pub entry_id: Option<u64>,
    pub video_id: Option<u64>,
    pub user_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "entry_id")]
    pub entry: BelongsTo<Option<Entry>>,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Option<Video>>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<Option<User>>,
}

impl FeaturedTheme {
    pub fn current() -> Condition {
        FeaturedTheme::start_at.is_past() & FeaturedTheme::end_at.is_future()
    }
}

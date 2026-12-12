use laravel::db::Condition;
use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "announcements")]
pub struct Announcement {
    #[key]
    #[column("announcement_id")]
    pub id: u64,
    pub content: String,
    pub start_at: Option<Timestamp>,
    pub end_at: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,
}

impl Announcement {
    pub fn current() -> Condition {
        Announcement::start_at.is_past() & Announcement::end_at.is_future()
    }
}

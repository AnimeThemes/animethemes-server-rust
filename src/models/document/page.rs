use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

#[model(table = "pages")]
pub struct Page {
    #[key]
    #[column("page_id")]
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub body: String,
    pub previous_id: Option<u64>,
    pub next_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "previous_id")]
    pub previous: BelongsTo<Option<Page>>,

    #[belongs_to(foreign_key = "next_id")]
    pub next: BelongsTo<Option<Page>>,
}

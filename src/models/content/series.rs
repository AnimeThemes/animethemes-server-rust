use laravel::model::{BelongsToMany, HasMany, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::anime_series::AnimeSeriesPivot;
use crate::models::content::{Anime, SubmissionEdge};
use crate::search::documents::SeriesDocument;

#[model(table = "series", searchable(document = SeriesDocument))]
pub struct Series {
    #[key]
    #[column("series_id")]
    pub id: u64,
    pub slug: String,
    pub title: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub anime: BelongsToMany<Anime, AnimeSeriesPivot>,
}

#[model(table = "draft_series")]
pub struct DraftSeries {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub slug: Option<String>,
    pub title: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "series_submission_id")]
    pub edges: HasMany<SubmissionEdge>,
}

impl Nameable for Series {
    fn label(&self) -> &'static str {
        "Series"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.title.clone())
    }
}

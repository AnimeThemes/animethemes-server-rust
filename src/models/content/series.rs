use laravel::model::{BelongsToMany, HasMany, Hooks, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::anime_series::AnimeSeriesPivot;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, AnimeSeries, SubmissionChange};
use crate::search::documents::SeriesDocument;

#[model(table = "series", searchable(document = SeriesDocument), hooks)]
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
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Series {
    fn label(&self) -> &'static str {
        "Series"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.title.clone())
    }
}

impl Hooks for Series {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Series>([self.id]).await?;

        forget_targets::<AnimeSeries>(
            AnimeSeries::query()
                .filter(AnimeSeries::series_id.eq(self.id))
                .select_column(AnimeSeries::id),
        )
        .await?;

        Ok(())
    }
}

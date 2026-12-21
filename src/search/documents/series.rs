use laravel::db::Builder;
use laravel::model::Relation;
use laravel::search::{Document, Searchable};

use crate::models::content::{Anime, Series};

#[derive(Debug, Clone, Document)]
pub struct SeriesDocument {
    #[search(text, filterable, sortable, weight = 10)]
    pub title: String,

    #[search(weight = 8)]
    pub anime_title_english: String,

    #[search(weight = 8)]
    pub anime_title_native: String,

    #[search(weight = 6)]
    pub anime_synonyms: String,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Series> for SeriesDocument {
    fn from(model: &Series) -> Self {
        Self {
            title: model.title.clone(),

            anime_title_english: model
                .anime
                .iter()
                .filter_map(|a| a.title_english.as_deref())
                .collect::<Vec<_>>()
                .join("\n"),

            anime_title_native: model
                .anime
                .iter()
                .filter_map(|a| a.title_native.as_deref())
                .collect::<Vec<_>>()
                .join("\n"),

            anime_synonyms: model
                .anime
                .iter()
                .map(|anime| {
                    anime
                        .synonyms
                        .iter()
                        .map(|synonym| synonym.text.as_str())
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .collect::<Vec<_>>()
                .join("\n"),

            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Series {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.with(Series::anime.with(Anime::synonyms))
    }
}

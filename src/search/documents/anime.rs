use laravel::search::Searchable;

use crate::models::content::Anime;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct AnimeDocument {
    #[search(text, filterable, sortable, weight = 8)]
    pub title: String,

    #[search(weight = 6)]
    pub title_english: Option<String>,

    #[search(weight = 6)]
    pub title_native: Option<String>,

    #[search(filterable)]
    pub format: Option<i32>,

    #[search(filterable, sortable)]
    pub season: Option<i32>,

    #[search(filterable, sortable)]
    pub year: Option<i32>,

    #[search(sortable)]
    pub created_at: i64,

    #[search(weight = 5)]
    pub synonyms: String,
}

impl From<&Anime> for AnimeDocument {
    fn from(model: &Anime) -> Self {
        Self {
            title: model.title.clone(),
            title_english: model.title_english.clone(),
            title_native: model.title_native.clone(),

            format: model.format.clone().map(|v| v as i32),
            season: model.season.clone().map(|v| v as i32),

            year: model.year,
            created_at: model.created_at.as_second(),

            synonyms: model
                .synonyms
                .iter()
                .map(|synonym| synonym.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

impl Searchable for Anime {
    fn indexed(query: laravel::db::Builder<Self>) -> laravel::db::Builder<Self> {
        query.with(Anime::synonyms)
    }
}

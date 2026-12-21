use laravel::search::Searchable;

use crate::models::content::Song;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct SongDocument {
    #[search(sortable, weight = 10)]
    pub title: Option<String>,

    #[search(sortable, weight = 8)]
    pub title_native: Option<String>,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Song> for SongDocument {
    fn from(model: &Song) -> Self {
        Self {
            title: model.title.clone(),
            title_native: model.title_native.clone(),
            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Song {}

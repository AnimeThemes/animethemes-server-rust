use laravel::search::Searchable;

use crate::models::content::Video;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct VideoDocument {
    #[search(weight = 10)]
    pub filename: String,

    #[search(weight = 4)]
    pub tags: String,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Video> for VideoDocument {
    fn from(model: &Video) -> Self {
        Self {
            filename: model.filename.clone(),
            tags: model.tags().clone(),
            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Video {}

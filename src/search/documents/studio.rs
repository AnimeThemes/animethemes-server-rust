use laravel::search::Searchable;

use crate::models::content::Studio;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct StudioDocument {
    #[search(text, filterable, sortable, weight = 10)]
    pub name: String,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Studio> for StudioDocument {
    fn from(model: &Studio) -> Self {
        Self {
            name: model.name.clone(),
            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Studio {}

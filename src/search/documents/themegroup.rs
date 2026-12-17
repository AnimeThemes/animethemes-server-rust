use laravel::search::Searchable;

use crate::models::content::ThemeGroup;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct ThemeGroupDocument {
    #[search(sortable, weight = 10)]
    pub name: String,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&ThemeGroup> for ThemeGroupDocument {
    fn from(model: &ThemeGroup) -> Self {
        Self {
            name: model.name.clone(),
            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for ThemeGroup {}

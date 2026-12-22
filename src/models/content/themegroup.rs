use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::{SubmissionEdge, Theme};
use crate::search::documents::ThemeGroupDocument;

#[model(table = "groups", searchable(document = ThemeGroupDocument))]
pub struct ThemeGroup {
    #[key]
    #[column("group_id")]
    pub id: u64,
    pub name: String,
    pub slug: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "group_id")]
    pub themes: HasMany<Theme>,
}

#[model(table = "draft_groups")]
pub struct DraftThemeGroup {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub name: Option<String>,
    pub slug: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "group_submission_id")]
    pub edges: HasMany<SubmissionEdge>,
}

impl Nameable for ThemeGroup {
    fn label(&self) -> &'static str {
        "Group"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.name.clone())
    }
}

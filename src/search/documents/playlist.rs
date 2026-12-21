use laravel::db::Builder;
use laravel::search::Searchable;

use crate::enums::list::PlaylistVisibility;
use crate::models::list::Playlist;

#[derive(Debug, Clone, laravel::search::Document)]
pub struct PlaylistDocument {
    #[search(sortable, weight = 10)]
    pub name: String,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Playlist> for PlaylistDocument {
    fn from(model: &Playlist) -> Self {
        Self {
            name: model.name.clone(),
            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Playlist {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.filter(Playlist::visibility.eq(PlaylistVisibility::Public))
    }
}

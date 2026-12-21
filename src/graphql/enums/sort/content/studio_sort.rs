use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Studio;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum StudioSort {
    Id,
    IdDesc,
    Name,
    NameDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for StudioSort {
    type Model = Studio;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Studio::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Studio::id.name()), Direction::Desc),
            Self::Name => (CursorSortKey::Column(Studio::name.name()), Direction::Asc),
            Self::NameDesc => (CursorSortKey::Column(Studio::name.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Studio::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Studio::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Studio::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Studio::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Studio::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Studio::id),
            Self::IdDesc => query.order_by(Studio::id.desc()),
            Self::Name => query.order_by(Studio::name),
            Self::NameDesc => query.order_by(Studio::name.desc()),
            Self::CreatedAt => query.order_by(Studio::created_at),
            Self::CreatedAtDesc => query.order_by(Studio::created_at.desc()),
            Self::UpdatedAt => query.order_by(Studio::updated_at),
            Self::UpdatedAtDesc => query.order_by(Studio::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

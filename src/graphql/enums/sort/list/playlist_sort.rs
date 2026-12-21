use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::list::Playlist;

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum PlaylistSort {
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

impl GraphQLSort for PlaylistSort {
    type Model = Playlist;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Playlist::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Playlist::id.name()), Direction::Desc),
            Self::Name => (CursorSortKey::Column(Playlist::name.name()), Direction::Asc),
            Self::NameDesc => (CursorSortKey::Column(Playlist::name.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Playlist::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Playlist::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Playlist::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Playlist::updated_at.name()), Direction::Desc),
            Self::Random => (
                CursorSortKey::Random {
                    id: Playlist::id.name(),
                },
                Direction::Asc,
            ),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Playlist::id),
            Self::IdDesc => query.order_by(Playlist::id.desc()),
            Self::Name => query.order_by(Playlist::name),
            Self::NameDesc => query.order_by(Playlist::name.desc()),
            Self::CreatedAt => query.order_by(Playlist::created_at),
            Self::CreatedAtDesc => query.order_by(Playlist::created_at.desc()),
            Self::UpdatedAt => query.order_by(Playlist::updated_at),
            Self::UpdatedAtDesc => query.order_by(Playlist::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

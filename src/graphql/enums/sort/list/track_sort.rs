use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::list::Track;

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum PlaylistTrackSort {
    Position,
    PositionDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for PlaylistTrackSort {
    type Model = Track;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Position => (CursorSortKey::Column(Track::position.name()), Direction::Asc),
            Self::PositionDesc => (CursorSortKey::Column(Track::position.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Track::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Track::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Track::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Track::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Track::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Position => query.order_by(Track::position),
            Self::PositionDesc => query.order_by(Track::position.desc()),
            Self::CreatedAt => query.order_by(Track::created_at),
            Self::CreatedAtDesc => query.order_by(Track::created_at.desc()),
            Self::UpdatedAt => query.order_by(Track::updated_at),
            Self::UpdatedAtDesc => query.order_by(Track::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

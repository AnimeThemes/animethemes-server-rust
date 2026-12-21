use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::user::Favorite;

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum FavoriteSort {
    Id,
    IdDesc,
    Position,
    PositionDesc,
    Random,
}

impl GraphQLSort for FavoriteSort {
    type Model = Favorite;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Favorite::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Favorite::id.name()), Direction::Desc),
            Self::Position => (CursorSortKey::Column(Favorite::position.name()), Direction::Asc),
            Self::PositionDesc => (CursorSortKey::Column(Favorite::position.name()), Direction::Desc),
            Self::Random => (
                CursorSortKey::Random {
                    id: Favorite::id.name(),
                },
                Direction::Asc,
            ),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Favorite::id),
            Self::IdDesc => query.order_by(Favorite::id.desc()),
            Self::Position => query.order_by(Favorite::position),
            Self::PositionDesc => query.order_by(Favorite::position.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

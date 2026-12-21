use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::user::WatchHistory;

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum WatchHistorySort {
    Id,
    IdDesc,
    Random,
}

impl GraphQLSort for WatchHistorySort {
    type Model = WatchHistory;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(WatchHistory::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(WatchHistory::id.name()), Direction::Desc),
            Self::Random => (
                CursorSortKey::Random {
                    id: WatchHistory::id.name(),
                },
                Direction::Asc,
            ),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(WatchHistory::id),
            Self::IdDesc => query.order_by(WatchHistory::id.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::user::Rating;

#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug, Hash)]
pub enum RatingSort {
    Score,
    ScoreDesc,
    Random,
}

impl GraphQLSort for RatingSort {
    type Model = Rating;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Score => (CursorSortKey::Column(Rating::score.name()), Direction::Asc),
            Self::ScoreDesc => (CursorSortKey::Column(Rating::score.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Rating::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Score => query.order_by(Rating::score),
            Self::ScoreDesc => query.order_by(Rating::score.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

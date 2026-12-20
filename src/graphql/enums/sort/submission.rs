use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Submission;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum SubmissionSort {
    Id,
    IdDesc,
    CreatedAt,
    CreatedAtDesc,
    Random,
}

impl GraphQLSort for SubmissionSort {
    type Model = Submission;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Submission::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Submission::id.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Submission::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Submission::created_at.name()), Direction::Desc),
            Self::Random => (
                CursorSortKey::Random {
                    id: Submission::id.name(),
                },
                Direction::Asc,
            ),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Submission::id),
            Self::IdDesc => query.order_by(Submission::id.desc()),
            Self::CreatedAt => query.order_by(Submission::created_at),
            Self::CreatedAtDesc => query.order_by(Submission::created_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Theme;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum ThemeSort {
    Id,
    IdDesc,
    Sequence,
    SequenceDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for ThemeSort {
    type Model = Theme;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Theme::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Theme::id.name()), Direction::Desc),
            Self::Sequence => (CursorSortKey::Column(Theme::sequence.name()), Direction::Asc),
            Self::SequenceDesc => (CursorSortKey::Column(Theme::sequence.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Theme::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Theme::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Theme::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Theme::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Theme::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Theme::id),
            Self::IdDesc => query.order_by(Theme::id.desc()),
            Self::Sequence => query.order_by(Theme::sequence),
            Self::SequenceDesc => query.order_by(Theme::sequence.desc()),
            Self::CreatedAt => query.order_by(Theme::created_at),
            Self::CreatedAtDesc => query.order_by(Theme::created_at.desc()),
            Self::UpdatedAt => query.order_by(Theme::updated_at),
            Self::UpdatedAtDesc => query.order_by(Theme::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

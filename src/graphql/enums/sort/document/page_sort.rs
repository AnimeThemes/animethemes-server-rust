use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::document::Page;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum PageSort {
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

impl GraphQLSort for PageSort {
    type Model = Page;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Page::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Page::id.name()), Direction::Desc),
            Self::Name => (CursorSortKey::Column(Page::name.name()), Direction::Asc),
            Self::NameDesc => (CursorSortKey::Column(Page::name.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Page::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Page::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Page::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Page::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Page::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Page::id),
            Self::IdDesc => query.order_by(Page::id.desc()),
            Self::Name => query.order_by(Page::name),
            Self::NameDesc => query.order_by(Page::name.desc()),
            Self::CreatedAt => query.order_by(Page::created_at),
            Self::CreatedAtDesc => query.order_by(Page::created_at.desc()),
            Self::UpdatedAt => query.order_by(Page::updated_at),
            Self::UpdatedAtDesc => query.order_by(Page::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

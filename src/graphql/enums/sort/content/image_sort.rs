use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Image;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum ImageSort {
    Id,
    IdDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for ImageSort {
    type Model = Image;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Image::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Image::id.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Image::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Image::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Image::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Image::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Image::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Image::id),
            Self::IdDesc => query.order_by(Image::id.desc()),
            Self::CreatedAt => query.order_by(Image::created_at),
            Self::CreatedAtDesc => query.order_by(Image::created_at.desc()),
            Self::UpdatedAt => query.order_by(Image::updated_at),
            Self::UpdatedAtDesc => query.order_by(Image::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

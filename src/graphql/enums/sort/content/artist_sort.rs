use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Artist;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum ArtistSort {
    Id,
    IdDesc,
    NameMain,
    NameMainDesc,
    NameNative,
    NameNativeDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for ArtistSort {
    type Model = Artist;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Artist::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Artist::id.name()), Direction::Desc),
            Self::NameMain => (CursorSortKey::Column(Artist::name.name()), Direction::Asc),
            Self::NameMainDesc => (CursorSortKey::Column(Artist::name.name()), Direction::Desc),
            Self::NameNative => (CursorSortKey::Column(Artist::name_native.name()), Direction::Asc),
            Self::NameNativeDesc => (CursorSortKey::Column(Artist::name_native.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Artist::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Artist::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Artist::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Artist::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Artist::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Artist::id),
            Self::IdDesc => query.order_by(Artist::id.desc()),
            Self::NameMain => query.order_by(Artist::name),
            Self::NameMainDesc => query.order_by(Artist::name.desc()),
            Self::NameNative => query.order_by(Artist::name_native),
            Self::NameNativeDesc => query.order_by(Artist::name_native.desc()),
            Self::CreatedAt => query.order_by(Artist::created_at),
            Self::CreatedAtDesc => query.order_by(Artist::created_at.desc()),
            Self::UpdatedAt => query.order_by(Artist::updated_at),
            Self::UpdatedAtDesc => query.order_by(Artist::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

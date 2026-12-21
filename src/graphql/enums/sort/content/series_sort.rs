use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Series;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum SeriesSort {
    Id,
    IdDesc,
    TitleRomaji,
    TitleRomajiDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for SeriesSort {
    type Model = Series;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Series::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Series::id.name()), Direction::Desc),
            Self::TitleRomaji => (CursorSortKey::Column(Series::title.name()), Direction::Asc),
            Self::TitleRomajiDesc => (CursorSortKey::Column(Series::title.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Series::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Series::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Series::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Series::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Series::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Series::id),
            Self::IdDesc => query.order_by(Series::id.desc()),
            Self::TitleRomaji => query.order_by(Series::title),
            Self::TitleRomajiDesc => query.order_by(Series::title.desc()),
            Self::CreatedAt => query.order_by(Series::created_at),
            Self::CreatedAtDesc => query.order_by(Series::created_at.desc()),
            Self::UpdatedAt => query.order_by(Series::updated_at),
            Self::UpdatedAtDesc => query.order_by(Series::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

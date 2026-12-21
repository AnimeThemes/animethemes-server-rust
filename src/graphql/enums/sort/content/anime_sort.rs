use async_graphql::Enum;
use laravel::db::{self, Builder, Direction};

use crate::graphql::cursor::{CursorSort, CursorSortKey};
use crate::graphql::enums::sort::GraphQLSort;
use crate::models::content::Anime;

#[derive(Enum, Copy, Clone, Eq, PartialEq)]
pub enum AnimeSort {
    Id,
    IdDesc,
    TitleRomaji,
    TitleRomajiDesc,
    TitleEnglish,
    TitleEnglishDesc,
    TitleNative,
    TitleNativeDesc,
    Year,
    YearDesc,
    CreatedAt,
    CreatedAtDesc,
    UpdatedAt,
    UpdatedAtDesc,
    Random,
}

impl GraphQLSort for AnimeSort {
    type Model = Anime;

    fn cursor_sort(&self) -> Option<CursorSort> {
        let (key, order) = match self {
            Self::Id => (CursorSortKey::Column(Anime::id.name()), Direction::Asc),
            Self::IdDesc => (CursorSortKey::Column(Anime::id.name()), Direction::Desc),
            Self::TitleRomaji => (CursorSortKey::Column(Anime::title.name()), Direction::Asc),
            Self::TitleRomajiDesc => (CursorSortKey::Column(Anime::title.name()), Direction::Desc),
            Self::TitleEnglish => (CursorSortKey::Column(Anime::title_english.name()), Direction::Asc),
            Self::TitleEnglishDesc => (CursorSortKey::Column(Anime::title_english.name()), Direction::Desc),
            Self::TitleNative => (CursorSortKey::Column(Anime::title_native.name()), Direction::Asc),
            Self::TitleNativeDesc => (CursorSortKey::Column(Anime::title_native.name()), Direction::Desc),
            Self::Year => (CursorSortKey::Column(Anime::year.name()), Direction::Asc),
            Self::YearDesc => (CursorSortKey::Column(Anime::year.name()), Direction::Desc),
            Self::CreatedAt => (CursorSortKey::Column(Anime::created_at.name()), Direction::Asc),
            Self::CreatedAtDesc => (CursorSortKey::Column(Anime::created_at.name()), Direction::Desc),
            Self::UpdatedAt => (CursorSortKey::Column(Anime::updated_at.name()), Direction::Asc),
            Self::UpdatedAtDesc => (CursorSortKey::Column(Anime::updated_at.name()), Direction::Desc),
            Self::Random => (CursorSortKey::Random { id: Anime::id.name() }, Direction::Asc),
        };

        Some(CursorSort { key, order })
    }

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model> {
        match self {
            Self::Id => query.order_by(Anime::id),
            Self::IdDesc => query.order_by(Anime::id.desc()),
            Self::TitleRomaji => query.order_by(Anime::title),
            Self::TitleRomajiDesc => query.order_by(Anime::title.desc()),
            Self::TitleEnglish => query.order_by(Anime::title_english),
            Self::TitleEnglishDesc => query.order_by(Anime::title_english.desc()),
            Self::TitleNative => query.order_by(Anime::title_native),
            Self::TitleNativeDesc => query.order_by(Anime::title_native.desc()),
            Self::Year => query.order_by(Anime::year),
            Self::YearDesc => query.order_by(Anime::year.desc()),
            Self::CreatedAt => query.order_by(Anime::created_at),
            Self::CreatedAtDesc => query.order_by(Anime::created_at.desc()),
            Self::UpdatedAt => query.order_by(Anime::updated_at),
            Self::UpdatedAtDesc => query.order_by(Anime::updated_at.desc()),
            Self::Random => query.order_by(db::random()),
        }
    }
}

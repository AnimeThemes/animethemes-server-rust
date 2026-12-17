use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::{self, Condition, Direction};
use laravel::model::Relation;

use crate::enums::content::{AnimeFormat, ThemeType};
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::content::theme_sort::ThemeSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::theme::Theme;
use crate::models::content::{Anime, Entry, Theme as ThemeModel};

#[derive(InputObject, Default)]
struct ThemeShuffleInput {
    r#type: Option<Vec<ThemeType>>,
    format: Option<AnimeFormat>,
    year_gte: Option<i16>,
    year_lte: Option<i16>,
    spoiler: Option<bool>,
}

#[derive(InputObject, Default)]
pub struct ThemeFilterInput {
    id_in: Option<Vec<u64>>,
    r#type: Option<ThemeType>,
}

#[derive(Default)]
pub struct ThemeQuery;

#[Object]
impl ThemeQuery {
    async fn theme_shuffle(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 15)] first: u64,
        input: Option<ThemeShuffleInput>,
    ) -> Result<Vec<Theme>> {
        let pagination = PaginationInput {
            after: None,
            before: None,
            first: Some(first as i32),
            last: None,
        };

        pagination.validate(ctx).await.extend()?;

        let input = input.unwrap_or_default();

        let mut condition = db::all(Vec::<Condition>::new());

        let mut anime_condition = db::all(Vec::<Condition>::new());

        let mut entry_condition = Entry::videos.exists();

        if let Some(r#type) = input.r#type {
            condition &= ThemeModel::r#type.is_in(r#type);
        }

        if let Some(format) = input.format {
            anime_condition &= Anime::format.eq(format);
        }

        if let Some(year_gte) = input.year_gte {
            anime_condition &= Anime::year.ge(year_gte);
        }

        if let Some(year_lte) = input.year_lte {
            anime_condition &= Anime::year.le(year_lte);
        }

        if let Some(spoiler) = input.spoiler {
            entry_condition &= Entry::spoiler.eq(spoiler);
        }

        condition &= ThemeModel::anime.exists_where(anime_condition);
        condition &= ThemeModel::entries.exists_where(entry_condition);

        let themes = ThemeModel::query()
            .filter(condition)
            .order_by(db::random())
            .limit(first)
            .get()
            .await?;

        Ok(themes.into_iter().map(Into::into).collect())
    }

    pub async fn theme_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<ThemeFilterInput>,
        sort: Option<Vec<ThemeSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Theme, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = ThemeModel::query()
            .filter(filter.id_in.map(|v| ThemeModel::id.is_in(v)))
            .filter(filter.r#type.map(|v| ThemeModel::r#type.eq(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(ThemeSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == ThemeModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(ThemeModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

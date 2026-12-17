use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::content::series_sort::SeriesSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::series::Series;
use crate::models::content::Series as SeriesModel;

#[derive(InputObject, Default)]
struct SeriesFilterInput {
    title_romaji_like: Option<String>,
}

#[derive(Default)]
pub struct SeriesQuery;

#[Object]
impl SeriesQuery {
    async fn series(&self, _ctx: &Context<'_>, slug: String) -> Result<Option<Series>> {
        let series = SeriesModel::query().filter(SeriesModel::slug.eq(slug)).first().await?;

        Ok(series.map(Into::into))
    }

    async fn series_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<SeriesFilterInput>,
        sort: Option<Vec<SeriesSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Series, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = SeriesModel::query().filter(filter.title_romaji_like.map(|v| SeriesModel::title.like(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(SeriesSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == SeriesModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(SeriesModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

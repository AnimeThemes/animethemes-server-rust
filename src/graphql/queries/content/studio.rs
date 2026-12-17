use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::content::studio_sort::StudioSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::studio::Studio;
use crate::models::content::Studio as StudioModel;

#[derive(InputObject, Default)]
struct StudioFilterInput {
    name_like: Option<String>,
}

#[derive(Default)]
pub struct StudioQuery;

#[Object]
impl StudioQuery {
    async fn studio(&self, _ctx: &Context<'_>, slug: String) -> Result<Option<Studio>> {
        let studio = StudioModel::query().filter(StudioModel::slug.eq(slug)).first().await?;

        Ok(studio.map(Into::into))
    }

    async fn studio_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<StudioFilterInput>,
        sort: Option<Vec<StudioSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Studio, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = StudioModel::query().filter(filter.name_like.map(|v| StudioModel::name.like(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(StudioSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == StudioModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(StudioModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

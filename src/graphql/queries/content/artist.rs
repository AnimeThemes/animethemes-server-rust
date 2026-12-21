use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::content::artist_sort::ArtistSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::artist::Artist;
use crate::models::content::Artist as ArtistModel;

#[derive(InputObject, Default)]
struct ArtistFilterInput {
    name_main_like: Option<String>,
}

#[derive(Default)]
pub struct ArtistQuery;

#[Object]
impl ArtistQuery {
    async fn artist(&self, _ctx: &Context<'_>, slug: String) -> Result<Option<Artist>> {
        let artist = ArtistModel::query().filter(ArtistModel::slug.eq(slug)).first().await?;

        Ok(artist.map(Into::into))
    }

    async fn artist_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<ArtistFilterInput>,
        sort: Option<Vec<ArtistSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Artist, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = ArtistModel::query().filter(filter.name_main_like.map(|v| ArtistModel::name.like(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(ArtistSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == ArtistModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(ArtistModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

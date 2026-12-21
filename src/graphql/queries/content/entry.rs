use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::entry::Entry;
use crate::models::content::Entry as EntryModel;

#[derive(InputObject, Default)]
pub struct EntryFilterInput {
    spoiler: Option<bool>,
}

#[derive(Default)]
pub struct EntryQuery;

#[Object]
impl EntryQuery {
    async fn entry(&self, _ctx: &Context<'_>, id: u64) -> Result<Option<Entry>> {
        let model = EntryModel::query().filter(EntryModel::id.eq(id)).first().await?;

        Ok(model.map(Into::into))
    }

    pub async fn most_popular_entries(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<EntryFilterInput>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Entry, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = EntryModel::query()
            .filter(filter.spoiler.map(|v| EntryModel::spoiler.eq(v)))
            .order_by(EntryModel::tracks_count.desc());

        let cursor_sorts = vec![
            CursorSort {
                key: CursorSortKey::Column(EntryModel::tracks_count.name()),
                order: Direction::Desc,
            },
            CursorSort {
                key: CursorSortKey::Column(EntryModel::created_at.name()),
                order: Direction::Asc,
            },
        ];

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

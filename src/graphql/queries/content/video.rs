use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::content::video_sort::VideoSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::video::Video;
use crate::models::content::Video as VideoModel;

#[derive(InputObject, Default)]
struct VideoFilterInput {
    nc: Option<bool>,
}

#[derive(Default)]
pub struct VideoQuery;

#[Object]
impl VideoQuery {
    async fn video(&self, _ctx: &Context<'_>, id: i32) -> Result<Option<Video>> {
        let model = VideoModel::query().filter(VideoModel::id.eq(id)).first().await?;

        Ok(model.map(Into::into))
    }

    async fn video_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<VideoFilterInput>,
        sort: Option<Vec<VideoSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Video, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = VideoModel::query().filter(filter.nc.map(|v| VideoModel::nc.eq(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(VideoSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == VideoModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(VideoModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

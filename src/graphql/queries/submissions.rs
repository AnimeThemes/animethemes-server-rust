use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::enums::SubmissionStatus;
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::submission::AnimeSubmissionSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::submissions::AnimeSubmission;
use crate::models::content::SubmissionAnime;

#[derive(InputObject, Default)]
pub struct AnimeSubmissionFilterInput {
    status: Option<SubmissionStatus>,
}

#[derive(Default)]
pub struct AnimeSubmissionQuery;

#[Object]
impl AnimeSubmissionQuery {
    async fn anime_submissions(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<AnimeSubmissionFilterInput>,
        sort: Option<Vec<AnimeSubmissionSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, AnimeSubmission, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = SubmissionAnime::query().filter(filter.status.map(|v| SubmissionAnime::status.eq(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(AnimeSubmissionSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == SubmissionAnime::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(SubmissionAnime::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

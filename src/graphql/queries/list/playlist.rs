use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::auth::Auth;
use laravel::db::Direction;

use crate::AppError;
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::list::playlist_sort::PlaylistSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::list::playlist::Playlist;
use crate::models::auth::User;
use crate::models::list::Playlist as PlaylistModel;
use crate::policies::list::playlist::PlaylistPolicy;

#[derive(InputObject, Default)]
struct PlaylistFilterInput {
    name_like: Option<String>,
    tracks_exist: Option<bool>,
}

#[derive(Default)]
pub struct PlaylistQuery;

#[Object]
impl PlaylistQuery {
    async fn playlist(&self, ctx: &Context<'_>, id: String) -> Result<Option<Playlist>> {
        let auth = ctx.data::<Auth<User>>()?;

        let playlist = PlaylistModel::query()
            .filter(PlaylistModel::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        auth.authorize(PlaylistPolicy::view, &playlist)
            .await
            .map_err(AppError::from)
            .extend()?;

        Ok(Some(playlist.into()))
    }

    async fn playlist_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<PlaylistFilterInput>,
        sort: Option<Vec<PlaylistSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Playlist, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let auth = ctx.data::<Auth<User>>()?;

        auth.authorize(PlaylistPolicy::view_any, ())
            .await
            .map_err(AppError::from)
            .extend()?;

        let filter = filter.unwrap_or_default();

        let mut query = PlaylistModel::query()
            .filter(PlaylistModel::public())
            .filter(filter.name_like.map(|v| PlaylistModel::name.like(v)));

        if filter.tracks_exist == Some(true) {
            query = query.has(PlaylistModel::tracks)
        }

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(PlaylistSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == PlaylistModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(PlaylistModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

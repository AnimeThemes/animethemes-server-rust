use async_graphql::connection::{Connection, DefaultConnectionName, EdgeNameType, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, OutputType, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};
use laravel::db::Direction;
use laravel::model::Relation;

use crate::AppError;
use crate::enums::SubmissionStatus;
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::submission::AnimeSubmissionSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::submissions::AnimeSubmission;
use crate::models::auth::User as UserModel;
use crate::models::content::{Anime, DraftAnime, SubmissionAnime};
use crate::policies::user::submission::SubmissionAnimePolicy;

#[derive(InputObject, Default)]
pub struct AnimeSubmissionFilterInput {
    title_like: Option<String>,
    status: Option<SubmissionStatus>,
    anime_id: Option<u64>,
}

#[derive(Default)]
pub struct AnimeSubmissionQuery;

pub struct AnimeSubmissionConnectionEdge;

impl EdgeNameType for AnimeSubmissionConnectionEdge {
    fn type_name<T: OutputType>() -> String {
        "AnimeSubmissionConnectionEdge".to_owned()
    }
}

#[Object]
impl AnimeSubmissionQuery {
    async fn anime_submission(&self, ctx: &Context<'_>, id: u64) -> Result<Option<AnimeSubmission>> {
        let user = ctx
            .data::<Auth<UserModel>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = SubmissionAnime::query()
            .filter(SubmissionAnime::id.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SubmissionAnimePolicy::view, &model)
            .await
            .map_err(AppError::from)
            .extend()?;

        Ok(Some(model.into()))
    }

    async fn anime_submissions(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<AnimeSubmissionFilterInput>,
        sort: Option<Vec<AnimeSubmissionSort>>,
    ) -> Result<
        Connection<
            OpaqueCursor<PaginationCursor>,
            AnimeSubmission,
            EmptyFields,
            EmptyFields,
            DefaultConnectionName,
            AnimeSubmissionConnectionEdge,
        >,
    > {
        let user = ctx
            .data::<Auth<UserModel>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        user.authorize(SubmissionAnimePolicy::view_any, ())
            .await
            .map_err(AppError::from)
            .extend()?;

        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = SubmissionAnime::query()
            .filter(filter.status.map(|v| SubmissionAnime::status.eq(v)))
            .filter(filter.anime_id.map(|v| SubmissionAnime::anime_id.eq(v)))
            .filter(filter.title_like.map(|v| {
                SubmissionAnime::anime.exists_where(Anime::title.like(v.clone()))
                    | SubmissionAnime::anime_submission.exists_where(DraftAnime::title.like(v))
            }));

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

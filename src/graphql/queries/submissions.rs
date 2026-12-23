use async_graphql::connection::{Connection, DefaultConnectionName, EdgeNameType, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, OutputType, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};
use laravel::db::Direction;
use laravel::model::{MorphRelation, MorphType};

use crate::AppError;
use crate::enums::{SubmissionStatus, SubmissionType};
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::submission::SubmissionSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::submissions::Submission;
use crate::models::auth::User as UserModel;
use crate::models::content::{Anime, Artist, DraftAnime, DraftArtist, Submission as SubmissionModel};
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Default)]
pub struct SubmissionFilterInput {
    title_like: Option<String>,
    r#type: Option<SubmissionType>,
    status: Option<SubmissionStatus>,
    anime_id: Option<u64>,
    artist_id: Option<u64>,
    moderator_id: Option<u64>,
}

#[derive(Default)]
pub struct SubmissionQuery;

pub struct SubmissionConnectionEdge;

impl EdgeNameType for SubmissionConnectionEdge {
    fn type_name<T: OutputType>() -> String {
        "SubmissionConnectionEdge".to_owned()
    }
}

#[Object]
impl SubmissionQuery {
    async fn submission(&self, ctx: &Context<'_>, id: u64) -> Result<Option<Submission>> {
        let user = ctx
            .data::<Auth<UserModel>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = SubmissionModel::query()
            .filter(SubmissionModel::id.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SubmissionPolicy::view, &model)
            .await
            .map_err(AppError::from)
            .extend()?;

        Ok(Some(model.into()))
    }

    async fn submissions(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<SubmissionFilterInput>,
        sort: Option<Vec<SubmissionSort>>,
    ) -> Result<
        Connection<
            OpaqueCursor<PaginationCursor>,
            Submission,
            EmptyFields,
            EmptyFields,
            DefaultConnectionName,
            SubmissionConnectionEdge,
        >,
    > {
        let user = ctx
            .data::<Auth<UserModel>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        user.authorize(SubmissionPolicy::view_any, ())
            .await
            .map_err(AppError::from)
            .extend()?;

        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = SubmissionModel::query()
            .filter(filter.status.map(|v| SubmissionModel::status.eq(v)))
            .filter(filter.r#type.map(|v| v.condition()))
            .filter(filter.anime_id.map(|v| {
                SubmissionModel::subject_type.eq(Some(MorphType::of::<Anime>()))
                    & SubmissionModel::subject_id.eq(Some(v))
            }))
            .filter(filter.artist_id.map(|v| {
                SubmissionModel::subject_type.eq(Some(MorphType::of::<Artist>()))
                    & SubmissionModel::subject_id.eq(Some(v))
            }))
            .filter(filter.moderator_id.map(|v| SubmissionModel::moderator_id.eq(v)))
            .filter(filter.title_like.map(|v| {
                SubmissionModel::subject
                    .of::<Anime>()
                    .exists_where(Anime::title.like(v.clone()))
                    | SubmissionModel::draft
                        .of::<DraftAnime>()
                        .exists_where(DraftAnime::title.like(v.clone()))
                    | SubmissionModel::subject
                        .of::<Artist>()
                        .exists_where(Artist::name.like(v.clone()))
                    | SubmissionModel::draft
                        .of::<DraftArtist>()
                        .exists_where(DraftArtist::name.like(v))
            }));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(SubmissionSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == SubmissionModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(SubmissionModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

use async_graphql::connection::{Connection, DefaultConnectionName, EmptyFields, OpaqueCursor};
use async_graphql::{ComplexObject, Context, Object, Result, ResultExt, SimpleObject};
use laravel::auth::{Auth, Authorizable};
use laravel::db::Direction;
use laravel::model::MorphRelation;

use crate::enums::SubmissionType;
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::list::playlist_sort::PlaylistSort;
use crate::graphql::enums::sort::submission::SubmissionSort;
use crate::graphql::enums::sort::user::favorite_sort::FavoriteSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::queries::submissions::SubmissionConnectionEdge;
use crate::graphql::types::content::submissions::Submission;
use crate::graphql::types::list::playlist::Playlist;
use crate::graphql::types::user::favorite::Favorite;
use crate::models::auth::User as UserModel;
use crate::models::content::{Entry as EntryModel, Submission as SubmissionModel};
use crate::models::list::Playlist as PlaylistModel;
use crate::models::user::Favorite as FavoriteModel;
use crate::policies::user::favorite::FavoritePolicy;
use crate::policies::user::profile::ProfilePolicy;

/// Represents an Themes account.
#[derive(Clone, SimpleObject)]
#[graphql(complex)]
pub struct User {
    /// The primary key of the resource
    pub id: u64,
    /// The username of the resource
    pub name: String,
}

impl From<UserModel> for User {
    fn from(model: UserModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
        }
    }
}

pub struct UserPermissions {
    owner: UserModel,
}

#[Object]
impl UserPermissions {
    async fn can_update_favorites(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(false);
        };

        Ok(user.can(FavoritePolicy::update_favorites, &self.owner).await?)
    }

    async fn can_delete_favorites(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(user) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(false);
        };

        Ok(user.can(FavoritePolicy::delete_favorites, &self.owner).await?)
    }
}

impl User {
    async fn can_view_lists(&self, ctx: &Context<'_>) -> Result<bool> {
        let Some(viewer) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(false);
        };

        let Some(owner) = UserModel::query().find(self.id).await? else {
            return Ok(false);
        };

        Ok(viewer.can(ProfilePolicy::view_lists, &owner).await?)
    }
}

#[ComplexObject]
impl User {
    /// What the authenticated user may do with this user's lists
    async fn permissions(&self) -> Result<Option<UserPermissions>> {
        let owner = UserModel::query().find(self.id).await?;

        Ok(owner.map(|owner| UserPermissions { owner }))
    }

    /// The playlists of the user
    async fn playlists(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<PlaylistSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Playlist, EmptyFields, EmptyFields>> {
        if !self.can_view_lists(ctx).await? {
            return Ok(Connection::new(false, false));
        }

        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let query = PlaylistModel::query().filter(PlaylistModel::user_id.eq(self.id));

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

    /// The favorites of the user
    async fn favorites(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<FavoriteSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Favorite, EmptyFields, EmptyFields>> {
        if !self.can_view_lists(ctx).await? {
            return Ok(Connection::new(false, false));
        }

        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let query = FavoriteModel::query()
            .filter(FavoriteModel::user_id.eq(self.id))
            .filter(FavoriteModel::favoriteable.of::<EntryModel>().exists());

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(FavoriteSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == FavoriteModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(FavoriteModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }

    /// The number of favorites of the user
    async fn favorites_count(&self, ctx: &Context<'_>) -> Result<u64> {
        if !self.can_view_lists(ctx).await? {
            return Ok(0);
        }

        Ok(FavoriteModel::query()
            .filter(FavoriteModel::user_id.eq(self.id))
            .filter(FavoriteModel::favoriteable.of::<EntryModel>().exists())
            .count()
            .await?)
    }

    /// The submissions of the user
    async fn submissions(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        r#type: Option<SubmissionType>,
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
        if !self.can_view_lists(ctx).await? {
            return Ok(Connection::new(false, false));
        }

        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let query = SubmissionModel::query()
            .filter(SubmissionModel::user_id.eq(self.id))
            .filter(r#type.map(|v| SubmissionModel::r#type.eq(v)));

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

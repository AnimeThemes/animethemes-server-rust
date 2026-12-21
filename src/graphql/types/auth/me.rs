use async_graphql::connection::{Connection, DefaultConnectionName, EmptyFields, OpaqueCursor};
use async_graphql::{ComplexObject, Context, InputObject, Result, ResultExt, SimpleObject};
use laravel::db::Direction;
use laravel::time::Timestamp;

use crate::enums::SubmissionType;
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::list::playlist_sort::PlaylistSort;
use crate::graphql::enums::sort::submission::SubmissionSort;
use crate::graphql::enums::sort::user::favorite_sort::FavoriteSort;
use crate::graphql::enums::sort::user::rating_sort::RatingSort;
use crate::graphql::enums::sort::user::watchhistory_sort::WatchHistorySort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::loaders::auth::user::user_favorites::{
    UserFavoritesLoader, UserFavoritesLoaderKey, UserFavoritesLoaderQuery,
};
use crate::graphql::loaders::auth::user::user_ratings::{
    UserRatingsLoader, UserRatingsLoaderKey, UserRatingsLoaderQuery,
};
use crate::graphql::loaders::auth::user::user_roles::UserRolesLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::queries::submissions::SubmissionConnectionEdge;
use crate::graphql::types::auth::role::Role;
use crate::graphql::types::content::submissions::Submission;
use crate::graphql::types::list::playlist::Playlist;
use crate::graphql::types::user::favorite::Favorite;
use crate::graphql::types::user::rating::Rating;
use crate::graphql::types::user::watchhistory::WatchHistory;
use crate::graphql::utils::{format_datetime, format_option_datetime};
use crate::models::auth::User;
use crate::models::content::Submission as SubmissionModel;
use crate::models::list::Playlist as PlaylistModel;
use crate::models::user::WatchHistory as WatchHistoryModel;

#[derive(InputObject, Clone, Debug, PartialEq, Eq, Hash)]
pub struct UserFavoritesFilterInput {
    pub entry_id: Option<u64>,
}

/// Represents an Themes account.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Me {
    /// The primary key of the resource
    pub id: u64,
    /// The username of the resource
    pub name: String,
    /// The email of the user
    pub email: String,

    #[graphql(skip)]
    pub email_verified_at: Option<Timestamp>,
    #[graphql(skip)]
    pub created_at: Timestamp,
    #[graphql(skip)]
    pub updated_at: Timestamp,
}

impl From<User> for Me {
    fn from(model: User) -> Self {
        Self {
            id: model.id,
            name: model.name,
            email: model.email,
            email_verified_at: model.email_verified_at,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[ComplexObject]
impl Me {
    /// The date the user verified their email
    async fn email_verified_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<Option<String>> {
        format_option_datetime(self.email_verified_at.as_ref(), &format)
    }

    /// The date that the resource was created
    async fn created_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    /// The date that the resource was updated
    async fn updated_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.updated_at, &format)
    }

    /// The playlists of the authenticated user.
    async fn playlists(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<PlaylistSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Playlist, EmptyFields, EmptyFields>> {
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

    /// The roles of the authenticated user.
    async fn roles(&self, ctx: &Context<'_>) -> Result<Vec<Role>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<UserRolesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(Role::from).collect())
    }

    /// The watch history of the authenticated user.
    async fn watch_history(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<WatchHistorySort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, WatchHistory, EmptyFields, EmptyFields>> {
        let query = WatchHistoryModel::query().filter(WatchHistoryModel::user_id.eq(self.id));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(WatchHistorySort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == WatchHistoryModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(WatchHistoryModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }

    /// The favorites of the authenticated user.
    async fn favorites(
        &self,
        ctx: &Context<'_>,
        filter: Option<UserFavoritesFilterInput>,
        sort: Option<Vec<FavoriteSort>>,
    ) -> Result<Vec<Favorite>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<UserFavoritesLoader>>();

        let models = loader
            .load_one(UserFavoritesLoaderKey {
                key: self.id,
                query: UserFavoritesLoaderQuery { filter, sort },
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(Favorite::from).collect())
    }

    /// The ratings of the authenticated user.
    async fn ratings(&self, ctx: &Context<'_>, sort: Option<Vec<RatingSort>>) -> Result<Vec<Rating>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<UserRatingsLoader>>();

        let models = loader
            .load_one(UserRatingsLoaderKey {
                key: self.id,
                query: UserRatingsLoaderQuery { sort },
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(Rating::from).collect())
    }

    /// The submissions of the authenticated user.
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

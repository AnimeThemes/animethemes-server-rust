use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::auth::user::User;
use crate::models::auth::{Role, Roles, User as UserModel};

#[derive(InputObject, Default)]
struct UserFilterInput {
    is_moderator: Option<bool>,
}

#[derive(Default)]
pub struct UserQuery;

#[Object]
impl UserQuery {
    async fn user(&self, name: String) -> Result<Option<User>> {
        let model = UserModel::query().filter(UserModel::name.eq(name)).first().await?;

        Ok(model.map(User::from))
    }

    async fn users(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<UserFilterInput>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, User, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let mut query = UserModel::query().order_by(UserModel::id);

        if let Some(filter) = filter {
            if let Some(is_moderator) = filter.is_moderator
                && is_moderator
            {
                query = query.has_where(
                    UserModel::roles,
                    Role::name.is_in([
                        Roles::Admin.as_ref(),
                        Roles::Encoder.as_ref(),
                        Roles::ContentModerator.as_ref(),
                    ]),
                );
            }
        }

        let cursor_sorts = vec![CursorSort {
            key: CursorSortKey::Column(UserModel::id.name()),
            order: Direction::Asc,
        }];

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

use std::ops::Deref;

use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::auth::Auth;
use laravel::db::Direction;
use laravel::model::Relation;

use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::document::page_sort::PageSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::document::page::Page;
use crate::models::auth::User;
use crate::models::document::{Page as PageModel, PageRole};
use crate::policies::document::page::PagePolicy;

#[derive(InputObject, Default)]
struct PageFilterInput {
    name_like: Option<String>,
}

#[derive(Default)]
pub struct PageQuery;

#[Object]
impl PageQuery {
    async fn page(&self, ctx: &Context<'_>, slug: String) -> Result<Option<Page>> {
        let auth = ctx.data::<Auth<User>>()?;

        let Some(page) = PageModel::query()
            .filter(PageModel::slug.eq(slug))
            .with(PageModel::page_roles.with(PageRole::role))
            .first()
            .await?
        else {
            return Ok(None);
        };

        if !auth.can(PagePolicy::view, (&page, &page.page_roles)).await? {
            return Ok(None);
        }

        Ok(Some(page.into()))
    }

    async fn page_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<PageFilterInput>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Page, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let user = ctx.data::<Auth<User>>()?.user().await?;

        let filter = filter.unwrap_or_default();

        let query = PageModel::query()
            .filter(PageModel::public_pages(
                user.as_ref()
                    .into_iter()
                    .flat_map(|user| user.roles.iter())
                    .map(Deref::deref),
            ))
            .filter(filter.name_like.map(|v| PageModel::name.like(v)));

        let cursor_sorts = vec![CursorSort {
            key: CursorSortKey::Column(PageModel::created_at.name()),
            order: Direction::Asc,
        }];

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }

    async fn blog_pages(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        sort: Option<Vec<PageSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Page, EmptyFields, EmptyFields>> {
        let user = ctx.data::<Auth<User>>()?.user().await?;

        let query = PageModel::query()
            .filter(PageModel::public_pages(
                user.as_ref()
                    .into_iter()
                    .flat_map(|user| user.roles.iter())
                    .map(Deref::deref),
            ))
            .filter(PageModel::slug.like("blog/%") | PageModel::slug.like("status/%"));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(PageSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == PageModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(PageModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }
}

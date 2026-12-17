use async_graphql::connection::{Connection, EmptyFields, OpaqueCursor};
use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::db::Direction;
use laravel::model::Relation;
use laravel::validation::Validate;

use crate::AppError;
use crate::enums::content::{AnimeFormat, AnimeSeason, ResourceSite};
use crate::graphql::cursor::{CursorSort, CursorSortKey, PaginationCursor, cursor_paginate};
use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::content::anime_sort::AnimeSort;
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::anime::Anime;
use crate::models::content::{Anime as AnimeModel, Resource};

#[derive(InputObject, Default)]
pub struct AnimeFilterInput {
    title_like: Option<String>,
    season: Option<AnimeSeason>,
    year: Option<i16>,
    format: Option<AnimeFormat>,
    #[graphql(skip)]
    pub animeyear_season: Option<AnimeSeason>,
    #[graphql(skip)]
    pub animeyear_year: Option<i16>,
}

#[derive(Default)]
pub struct AnimeQuery;

#[Object]
impl AnimeQuery {
    async fn anime(&self, _ctx: &Context<'_>, slug: String) -> Result<Option<Anime>> {
        let anime = AnimeModel::query().filter(AnimeModel::slug.eq(slug)).first().await?;

        Ok(anime.map(Into::into))
    }

    pub async fn anime_connection(
        &self,
        ctx: &Context<'_>,
        pagination: Option<PaginationInput>,
        filter: Option<AnimeFilterInput>,
        sort: Option<Vec<AnimeSort>>,
    ) -> Result<Connection<OpaqueCursor<PaginationCursor>, Anime, EmptyFields, EmptyFields>> {
        if let Some(pagination) = &pagination {
            pagination.validate(ctx).await.extend()?;
        }

        let filter = filter.unwrap_or_default();

        let query = AnimeModel::query()
            .filter(filter.title_like.map(|v| AnimeModel::title.like(v)))
            .filter(filter.season.map(|v| AnimeModel::season.eq(v)))
            .filter(filter.year.map(|v| AnimeModel::year.eq(v)))
            .filter(filter.format.map(|v| AnimeModel::format.eq(v)))
            .filter(filter.animeyear_season.map(|v| AnimeModel::season.eq(v)))
            .filter(filter.animeyear_year.map(|v| AnimeModel::year.eq(v)));

        let mut cursor_sorts = sort
            .as_deref()
            .unwrap_or_default()
            .iter()
            .filter_map(AnimeSort::cursor_sort)
            .collect::<Vec<_>>();

        if !cursor_sorts.iter().any(|sort| {
            matches!(
                &sort.key,
                CursorSortKey::Column(column)
                    if *column == AnimeModel::id.name()
            )
        }) {
            cursor_sorts.push(CursorSort {
                key: CursorSortKey::Column(AnimeModel::id.name()),
                order: Direction::Asc,
            });
        }

        cursor_paginate(query, ctx, cursor_sorts, pagination).await
    }

    /// Filter anime by its external id on given site
    pub async fn filter_anime_by_external_site(
        &self,
        _ctx: &Context<'_>,
        site: ResourceSite,
        id: Option<Vec<u64>>,
        link: Option<String>,
    ) -> Result<Vec<Anime>> {
        let input = FilterAnimeByExternalSiteInput {
            id,
            link: link.filter(|s| !s.trim().is_empty()),
        };

        input.validate().await.map_err(AppError::from).extend()?;

        let FilterAnimeByExternalSiteInput { id, link } = input;

        let mut condition = Resource::site.eq(site);

        if let Some(ids) = id {
            condition &= Resource::external_id.is_in(ids);
        }

        if let Some(link) = link {
            condition &= Resource::link.eq(link);
        }

        let models = AnimeModel::query()
            .filter(AnimeModel::resources.exists_where(condition))
            .get()
            .await?;

        Ok(models.into_iter().map(Anime::from).collect())
    }
}

#[derive(Validate)]
struct FilterAnimeByExternalSiteInput {
    #[validate(
        required_without(link)
            .message("Either 'id' or 'link' must be provided"),
        max_items(100)
            .message("'Id' must contain at most 100 entries")
    )]
    id: Option<Vec<u64>>,

    #[validate(
        required_without(id)
            .message("Either 'id' or 'link' must be provided")
    )]
    link: Option<String>,
}

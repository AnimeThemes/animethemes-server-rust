use async_graphql::{Context, Error, InputObject, Object, ObjectType};
use laravel::pagination::Paginator;
use laravel::search::{Query as SearchBuilder, Searchable};
use serde_json::json;

use crate::Result;
use crate::enums::content::{AnimeFormat, AnimeSeason, ThemeType};
use crate::graphql::enums::search_sort::{
    SearchAnimeSort, SearchArtistSort, SearchPlaylistSort, SearchSeriesSort, SearchSort, SearchStudioSort,
    SearchThemeSort,
};
use crate::graphql::inputs::pagination_input::PaginationInput;
use crate::graphql::types::content::anime::Anime;
use crate::graphql::types::content::artist::Artist;
use crate::graphql::types::content::series::Series;
use crate::graphql::types::content::song::Song;
use crate::graphql::types::content::studio::Studio;
use crate::graphql::types::content::theme::Theme;
use crate::graphql::types::content::themegroup::ThemeGroup;
use crate::graphql::types::content::video::Video;
use crate::graphql::types::list::playlist::Playlist;
use crate::graphql::types::{OffsetPageInfo, OffsetPagination};
use crate::models::content::{
    Anime as AnimeModel, Artist as ArtistModel, Series as SeriesModel, Song as SongModel, Studio as StudioModel,
    Theme as ThemeModel, ThemeGroup as ThemeGroupModel, Video as VideoModel,
};
use crate::models::list::Playlist as PlaylistModel;

pub struct Search {
    term: String,
    first: i32,
    page: i32,
}

impl Search {
    async fn paginate<M, T>(
        &self,
        query: SearchBuilder<M>,
        filter_by: Option<String>,
        sort_by: Vec<String>,
    ) -> Result<OffsetPagination<T>>
    where
        M: Searchable,
        T: ObjectType + From<M>,
    {
        let mut options = json!({});

        if let Some(filter) = filter_by {
            if filter.contains('*') {
                options["max_filter_by_candidates"] = json!(1000);
            }

            options["filter_by"] = json!(filter);
        }

        if !sort_by.is_empty() {
            options["sort_by"] = json!(sort_by.join(","));
        }

        let query = query.options(options);

        let paginator = query
            .paginate(self.first as u64)
            .page(self.page as u64)
            .await
            .map_err(|error| {
                tracing::error!(%error, "Search failed");
                Error::new("Search failed")
            })?;

        convert_type(paginator)
    }
}

fn sort_keys<S: SearchSort>(sort: Option<Vec<S>>) -> Vec<String> {
    sort.unwrap_or_default()
        .into_iter()
        .map(|sort| sort.sort_key().to_string())
        .collect()
}

// Prefix filters are Typesense expressions. Reject filter syntax from user input.
fn prefix_filter(field: &str, prefix: &str) -> Result<String> {
    if prefix.is_empty()
        || !prefix
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.'))
    {
        return Err(Error::new("Invalid search prefix").into());
    }

    Ok(format!("{field}:={prefix}*"))
}

// The numeric enum casts below assume the Rust discriminants match the
// integer values already stored in the Typesense index.

#[derive(InputObject, Default)]
struct SearchAnimeFilterInput {
    title_romaji_prefix: Option<String>,
    season: Option<AnimeSeason>,
    year: Option<i16>,
    format: Option<AnimeFormat>,
}

impl SearchAnimeFilterInput {
    pub fn to_typesense_filter(&self) -> Result<Option<String>> {
        let mut filters = Vec::new();

        if let Some(title_prefix) = &self.title_romaji_prefix {
            filters.push(prefix_filter("title", title_prefix)?);
        }

        if let Some(season) = self.season {
            filters.push(format!("season:={}", season as i32));
        }

        if let Some(year) = self.year {
            filters.push(format!("year:={}", year));
        }

        if let Some(format) = self.format {
            filters.push(format!("format:={}", format as i32));
        }

        Ok((!filters.is_empty()).then(|| filters.join(" && ")))
    }
}

#[derive(InputObject, Default)]
struct SearchArtistFilterInput {
    name_main_prefix: Option<String>,
}

impl SearchArtistFilterInput {
    pub fn to_typesense_filter(&self) -> Result<Option<String>> {
        let mut filters = Vec::new();

        if let Some(name_main_prefix) = &self.name_main_prefix {
            filters.push(prefix_filter("name", name_main_prefix)?);
        }

        Ok((!filters.is_empty()).then(|| filters.join(" && ")))
    }
}

#[derive(InputObject, Default)]
struct SearchSeriesFilterInput {
    title_romaji_prefix: Option<String>,
}

impl SearchSeriesFilterInput {
    pub fn to_typesense_filter(&self) -> Result<Option<String>> {
        let mut filters = Vec::new();

        if let Some(title_romaji_prefix) = &self.title_romaji_prefix {
            filters.push(prefix_filter("title", title_romaji_prefix)?);
        }

        Ok((!filters.is_empty()).then(|| filters.join(" && ")))
    }
}

#[derive(InputObject, Default)]
struct SearchStudioFilterInput {
    name_prefix: Option<String>,
}

impl SearchStudioFilterInput {
    pub fn to_typesense_filter(&self) -> Result<Option<String>> {
        let mut filters = Vec::new();

        if let Some(name_prefix) = &self.name_prefix {
            filters.push(prefix_filter("name", name_prefix)?);
        }

        Ok((!filters.is_empty()).then(|| filters.join(" && ")))
    }
}

#[derive(InputObject, Default)]
struct SearchThemeFilterInput {
    song_title_romaji_prefix: Option<String>,
    r#type: Option<ThemeType>,
}

impl SearchThemeFilterInput {
    pub fn to_typesense_filter(&self) -> Result<Option<String>> {
        let mut filters = Vec::new();

        if let Some(song_title_romaji_prefix) = &self.song_title_romaji_prefix {
            filters.push(prefix_filter("song_title", song_title_romaji_prefix)?);
        }

        if let Some(r#type) = &self.r#type {
            filters.push(format!("type:{}", *r#type as i32));
        }

        Ok((!filters.is_empty()).then(|| filters.join(" && ")))
    }
}

/// Returns a listing of resources that match a given search term.
#[Object]
impl Search {
    /// The anime results of the search.
    async fn anime(
        &self,
        filter: Option<SearchAnimeFilterInput>,
        sort: Option<Vec<SearchAnimeSort>>,
    ) -> Result<OffsetPagination<Anime>> {
        let filter_by = filter
            .as_ref()
            .map(|filter| filter.to_typesense_filter())
            .transpose()?
            .flatten();

        self.paginate(AnimeModel::search(self.term.as_str()), filter_by, sort_keys(sort))
            .await
    }

    /// The artists results of the search.
    async fn artists(
        &self,
        filter: Option<SearchArtistFilterInput>,
        sort: Option<Vec<SearchArtistSort>>,
    ) -> Result<OffsetPagination<Artist>> {
        let filter_by = filter
            .as_ref()
            .map(|filter| filter.to_typesense_filter())
            .transpose()?
            .flatten();

        self.paginate(ArtistModel::search(self.term.as_str()), filter_by, sort_keys(sort))
            .await
    }

    /// The themes results of the search.
    async fn themes(
        &self,
        filter: Option<SearchThemeFilterInput>,
        sort: Option<Vec<SearchThemeSort>>,
    ) -> Result<OffsetPagination<Theme>> {
        let filter_by = filter
            .as_ref()
            .map(|filter| filter.to_typesense_filter())
            .transpose()?
            .flatten();

        self.paginate(ThemeModel::search(self.term.as_str()), filter_by, sort_keys(sort))
            .await
    }

    /// The playlists results of the search.
    async fn playlists(&self, sort: Option<Vec<SearchPlaylistSort>>) -> Result<OffsetPagination<Playlist>> {
        self.paginate(PlaylistModel::search(self.term.as_str()), None, sort_keys(sort))
            .await
    }

    /// The series results of the search.
    async fn series(
        &self,
        filter: Option<SearchSeriesFilterInput>,
        sort: Option<Vec<SearchSeriesSort>>,
    ) -> Result<OffsetPagination<Series>> {
        let filter_by = filter
            .as_ref()
            .map(|filter| filter.to_typesense_filter())
            .transpose()?
            .flatten();

        self.paginate(SeriesModel::search(self.term.as_str()), filter_by, sort_keys(sort))
            .await
    }

    /// The songs results of the search.
    async fn songs(&self) -> Result<OffsetPagination<Song>> {
        self.paginate(SongModel::search(self.term.as_str()), None, Vec::new())
            .await
    }

    /// The studios results of the search.
    async fn studios(
        &self,
        filter: Option<SearchStudioFilterInput>,
        sort: Option<Vec<SearchStudioSort>>,
    ) -> Result<OffsetPagination<Studio>> {
        let filter_by = filter
            .as_ref()
            .map(|filter| filter.to_typesense_filter())
            .transpose()?
            .flatten();

        self.paginate(StudioModel::search(self.term.as_str()), filter_by, sort_keys(sort))
            .await
    }

    /// The videos results of the search.
    async fn videos(&self) -> Result<OffsetPagination<Video>> {
        self.paginate(VideoModel::search(self.term.as_str()), None, Vec::new())
            .await
    }

    /// The group results of the search.
    async fn groups(&self) -> Result<OffsetPagination<ThemeGroup>> {
        self.paginate(ThemeGroupModel::search(self.term.as_str()), None, Vec::new())
            .await
    }
}

#[derive(Default)]
pub struct SearchQuery;

#[Object]
impl SearchQuery {
    async fn search(
        &self,
        ctx: &Context<'_>,
        search: String,
        #[graphql(default = 10)] first: i32,
        #[graphql(default = 1)] page: i32,
    ) -> Result<Search> {
        let pagination = PaginationInput {
            after: None,
            before: None,
            first: Some(first),
            last: None,
        };

        pagination.validate(ctx).await?;

        if first < 1 || page < 1 {
            return Err(Error::new("Invalid pagination").into());
        }

        Ok(Search {
            term: search,
            first,
            page,
        })
    }
}

fn convert_type<T, M>(paginator: Paginator<M>) -> Result<OffsetPagination<T>>
where
    T: ObjectType + From<M>,
{
    let total = paginator.total();
    let first = paginator.per_page();
    let page = paginator.current_page();
    let offset = page.saturating_sub(1).saturating_mul(first);
    let has_next_page = paginator.has_more_pages();

    Ok(OffsetPagination {
        data: paginator.into_items().into_iter().map(T::from).collect(),
        page_info: OffsetPageInfo {
            total: total.try_into().map_err(|_| Error::new("Invalid total"))?,
            offset: offset.try_into().map_err(|_| Error::new("Invalid offset"))?,
            first: first.try_into().map_err(|_| Error::new("Invalid page size"))?,
            has_previous_page: page > 1,
            has_next_page,
        },
    })
}

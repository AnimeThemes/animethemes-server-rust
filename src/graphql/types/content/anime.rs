use async_graphql::connection::{Connection, Edge, EmptyFields};
use async_graphql::{ComplexObject, Context, Result, SimpleObject};
use laravel::auth::{Auth, Authorizable};

use crate::enums::LocalizedEnum;
use crate::enums::content::{AnimeFormat, AnimeSeason};
use crate::graphql::loaders::content::anime::anime_images::AnimeImagesLoader;
use crate::graphql::loaders::content::anime::anime_resources::AnimeResourcesLoader;
use crate::graphql::loaders::content::anime::anime_series::AnimeSeriesLoader;
use crate::graphql::loaders::content::anime::anime_studios::AnimeStudiosLoader;
use crate::graphql::loaders::content::anime::anime_synonyms::AnimeSynonymsLoader;
use crate::graphql::loaders::content::anime::anime_themes::ThemesLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::anime_series::{AnimeSeriesConnection, AnimeSeriesEdge, AnimeSeriesEdgeFields};
use crate::graphql::types::content::anime_studios::{AnimeStudioConnection, AnimeStudioEdge, AnimeStudioEdgeFields};
use crate::graphql::types::content::image::Image;
use crate::graphql::types::content::imageable::{ImageableConnection, ImageableEdge, ImageableEdgeFields};
use crate::graphql::types::content::resource::ExternalResource;
use crate::graphql::types::content::resourceable::{ResourceableConnection, ResourceableEdge, ResourceableEdgeFields};
use crate::graphql::types::content::series::Series;
use crate::graphql::types::content::studio::Studio;
use crate::graphql::types::content::synonym::Synonym;
use crate::graphql::types::content::theme::Theme;
use crate::models::auth::User;
use crate::models::content::{Anime as AnimeModel, DraftAnime as DraftAnimeModel};
use crate::policies::user::submission::SubmissionAnimePolicy;

#[derive(SimpleObject)]
pub struct AnimeTitle {
    romaji: String,
    english: Option<String>,
    native: Option<String>,
}

/// Represents a production with at least one opening or ending sequence.
///
/// For example, Bakemonogatari is an anime production with five opening sequences and one ending sequence.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Anime {
    /// The primary key of the resource
    pub id: u64,
    /// The primary title of the anime
    pub title: AnimeTitle,
    /// The format of the anime
    pub format: Option<AnimeFormat>,
    /// The localized string value of the format field
    pub format_localized: Option<String>,
    /// The premiere season of the anime
    pub season: Option<AnimeSeason>,
    /// The localized string value of the season field
    pub season_localized: Option<String>,
    /// The URL slug & route key of the resource
    pub slug: String,
    /// The brief summary of the anime
    pub synopsis: Option<String>,
    /// The premiere season year of the anime
    pub year: Option<i32>,

    #[graphql(skip)]
    pub mod_notes: Option<String>,
}

#[ComplexObject]
impl Anime {
    /// Notes visible only to moderators
    async fn mod_notes(&self, ctx: &Context<'_>) -> Result<Option<String>> {
        let Some(user) = ctx.data::<Auth<User>>()?.user().await? else {
            return Ok(None);
        };

        if !user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
            return Ok(None);
        }

        Ok(self.mod_notes.clone())
    }

    /// The URL for the anime page on the website
    async fn site_url(&self, _ctx: &Context<'_>) -> String {
        format!("https://animethemes.moe/anime/{}", self.slug)
    }

    async fn synonyms(&self, ctx: &Context<'_>) -> Result<Vec<Synonym>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeSynonymsLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(Synonym::from).collect())
    }

    async fn themes(&self, ctx: &Context<'_>) -> Result<Vec<Theme>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ThemesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(Theme::from).collect())
    }

    #[graphql(deprecation = "Use imagesV2 instead")]
    async fn images(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Connection<u64, Image, EmptyFields, ImageableEdgeFields, ImageableConnection, ImageableEdge>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeImagesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for model in models {
            connection.edges.push(Edge::with_additional_fields(
                model.id,
                model.clone().into(),
                ImageableEdgeFields {
                    depth: model.depth,
                    created_at: model.created_at,
                    updated_at: model.updated_at,
                },
            ));
        }

        Ok(connection)
    }

    async fn images_v2(&self, ctx: &Context<'_>) -> Result<Vec<Image>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeImagesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(Image::from).collect())
    }

    #[graphql(deprecation = "Use resourcesV2 instead")]
    async fn resources(
        &self,
        ctx: &Context<'_>,
    ) -> Result<
        Connection<
            u64,
            ExternalResource,
            EmptyFields,
            ResourceableEdgeFields,
            ResourceableConnection,
            ResourceableEdge,
        >,
    > {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeResourcesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for model in models {
            connection.edges.push(Edge::with_additional_fields(
                model.id,
                model.clone().into(),
                ResourceableEdgeFields {
                    r#as: model.r#as,
                    created_at: model.created_at,
                    updated_at: model.updated_at,
                },
            ));
        }

        Ok(connection)
    }

    async fn resources_v2(&self, ctx: &Context<'_>) -> Result<Vec<ExternalResource>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeResourcesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(ExternalResource::from).collect())
    }

    async fn series(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Connection<u64, Series, EmptyFields, AnimeSeriesEdgeFields, AnimeSeriesConnection, AnimeSeriesEdge>>
    {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeSeriesLoader>>();

        let rows = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for (pivot, series) in rows {
            connection.edges.push(Edge::with_additional_fields(
                series.id,
                series.into(),
                AnimeSeriesEdgeFields {
                    id: pivot.id,
                    created_at: pivot.created_at,
                    updated_at: pivot.updated_at,
                },
            ));
        }

        Ok(connection)
    }

    async fn studios(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Connection<u64, Studio, EmptyFields, AnimeStudioEdgeFields, AnimeStudioConnection, AnimeStudioEdge>>
    {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeStudiosLoader>>();

        let rows = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for (pivot, studio) in rows {
            connection.edges.push(Edge::with_additional_fields(
                studio.id,
                studio.into(),
                AnimeStudioEdgeFields {
                    id: pivot.id,
                    created_at: pivot.created_at,
                    updated_at: pivot.updated_at,
                },
            ));
        }

        Ok(connection)
    }
}

impl From<AnimeModel> for Anime {
    fn from(model: AnimeModel) -> Self {
        Self {
            id: model.id,
            title: AnimeTitle {
                romaji: model.title,
                english: model.title_english,
                native: model.title_native,
            },
            format: model.format,
            format_localized: model.format.map(|f| f.localize().to_string()),
            season: model.season,
            season_localized: model.season.map(|s| s.localize().to_string()),
            slug: model.slug,
            synopsis: model.synopsis,
            year: model.year,
            mod_notes: model.mod_notes,
        }
    }
}

#[derive(SimpleObject)]
pub struct DraftAnimeTitle {
    romaji: Option<String>,
    english: Option<String>,
    native: Option<String>,
}

#[derive(SimpleObject)]
pub struct DraftAnime {
    pub id: u64,
    pub title: DraftAnimeTitle,
    pub format: Option<AnimeFormat>,
    pub format_localized: Option<String>,
    pub season: Option<AnimeSeason>,
    pub season_localized: Option<String>,
    pub slug: Option<String>,
    pub synopsis: Option<String>,
    pub year: Option<i32>,
}

impl From<DraftAnimeModel> for DraftAnime {
    fn from(model: DraftAnimeModel) -> Self {
        Self {
            id: model.id,
            title: DraftAnimeTitle {
                romaji: model.title,
                english: model.title_english,
                native: model.title_native,
            },
            format: model.format,
            format_localized: model.format.map(|value| value.localize().to_string()),
            season: model.season,
            season_localized: model.season.map(|value| value.localize().to_string()),
            slug: model.slug,
            synopsis: model.synopsis,
            year: model.year,
        }
    }
}

use std::time::Duration;

use async_graphql::SimpleObject;
use laravel::http::client::reqwest::{Client, RequestBuilder, redirect};
use laravel::model::{MorphRelation, create};
use laravel::str::Str;
use serde_json::{Value, json};
use url::Url;

use crate::actions::entities::content::image::UploadImageAction;
use crate::actions::storage;
use crate::enums::content::{ImageFacet, ResourceSite};
use crate::jobs::CreateSmallCoverJob;
use crate::models::content::{Anime, AnimeStudio, Image, Resource, Studio};
use crate::{AppError, Result};

const ANIZIP_MAPPING: [(ResourceSite, &str, &str); 3] = [
    (ResourceSite::Anidb, "anidb_id", "https://anidb.net/anime"),
    (
        ResourceSite::Livechart,
        "livechart_id",
        "https://www.livechart.me/anime",
    ),
    (ResourceSite::MAL, "mal_id", "https://myanimelist.net/anime"),
];

const ANILIST_SITES: [(ResourceSite, &str); 8] = [
    (ResourceSite::OfficialSite, "Official Site"),
    (ResourceSite::X, "Twitter"),
    (ResourceSite::Netflix, "Netflix"),
    (ResourceSite::Crunchyroll, "Crunchyroll"),
    (ResourceSite::Hidive, "HIDIVE"),
    (ResourceSite::AmazonPrimeVideo, "Amazon Prime Video"),
    (ResourceSite::Hulu, "Hulu"),
    (ResourceSite::DisneyPlus, "Disney Plus"),
];

const ANILIST_QUERY: &str = r#"
    query BackfillAnime($id: Int!) {
        Media(id: $id, type: ANIME) {
            coverImage {
                extraLarge
            }
            externalLinks {
                site
                url
                language
            }
            studios(isMain: true) {
                nodes {
                    name
                }
            }
        }
    }
"#;

#[derive(Default, SimpleObject)]
pub struct BackfillAnimeResult {
    pub resources: usize,
    pub cover: bool,
    pub studios: usize,
    pub warnings: Vec<String>,
}

pub struct BackfillAnimeAction;

impl BackfillAnimeAction {
    pub async fn run(id: u64) -> Result<BackfillAnimeResult> {
        let anime = Anime::find_or_fail(id).await?;

        let anilist_id = Resource::query()
            .filter(
                Resource::resourceable.is(&anime)
                    & Resource::site.eq(ResourceSite::Anilist)
                    & Resource::external_id.gt(0),
            )
            .first()
            .await?
            .and_then(|resource| resource.external_id)
            .ok_or_else(|| {
                AppError::ForbiddenWithMessage(
                    "Save an AniList resource with an external ID before running backfill.".into(),
                )
            })?;

        let client = Client::builder()
            .redirect(redirect::Policy::none())
            .timeout(Duration::from_secs(8))
            .user_agent("AnimeThemes")
            .build()
            .map_err(|error| AppError::Internal(laravel::Error::new(500, error)))?;

        let mut result = BackfillAnimeResult::default();

        let (mappings, anilist) = tokio::join!(
            fetch_json(client.get(format!("https://api.ani.zip/v1/mappings?anilist_id={anilist_id}"))),
            fetch_json(client.post("https://graphql.anilist.co").json(&json!({
                "query": ANILIST_QUERY,
                "variables": {
                    "id": anilist_id,
                },
            }))),
        );

        let mappings = mappings.unwrap_or_else(|error| {
            tracing::warn!(id, %error, "AniZip backfill request failed");
            result.warnings.push("Could not load catalog links from AniZip.".into());
            Value::Null
        });

        let media = match anilist {
            Ok(mut response) if !response["data"]["Media"].is_null() => response["data"]["Media"].take(),
            Ok(_) => {
                result.warnings.push("AniList did not return this anime.".into());
                Value::Null
            }
            Err(error) => {
                tracing::warn!(id, %error, "AniList backfill request failed");
                result.warnings.push("Could not load data from AniList.".into());
                Value::Null
            }
        };

        let anizip_retrieved_links = ANIZIP_MAPPING.into_iter().filter_map(|(site, key, base)| {
            let value = &mappings[key];

            let id = value
                .as_i64()
                .and_then(|id| i32::try_from(id).ok())
                .or_else(|| value.as_str()?.parse().ok())
                .filter(|id| *id > 0)?;

            Some((site, format!("{base}/{id}"), Some(id)))
        });

        let anilist_links = media["externalLinks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|link| {
                let name = link["site"].as_str()?;

                let &(site, _) = ANILIST_SITES.iter().find(|&&(_, candidate)| candidate == name)?;

                let language = &link["language"];

                if matches!(site, ResourceSite::OfficialSite | ResourceSite::X)
                    && !language.is_null()
                    && language.as_str() != Some("Japanese")
                {
                    return None;
                }

                let url = link["url"].as_str()?.trim();

                let mut url = Url::parse(url)
                    .or_else(|_| Url::parse(&format!("https://{url}")))
                    .ok()?;

                url.set_scheme("https").ok()?;

                Some((site, url.to_string(), None))
            });

        let tx = laravel::db::begin().await?;

        let anime = Anime::query()
            .filter(Anime::id.eq(id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        let mut sites = Resource::query()
            .filter(Resource::resourceable.is(&anime))
            .get()
            .await?
            .into_iter()
            .map(|resource| resource.site)
            .collect::<Vec<_>>();

        for (site, url, id) in anizip_retrieved_links.chain(anilist_links) {
            if !sites.contains(&site) {
                Resource::create()
                    .resourceable(&anime)
                    .site(site)
                    .link(url)
                    .external_id(id)
                    .await?;

                sites.push(site);

                result.resources += 1;
            }
        }

        for node in media["studios"]["nodes"].as_array().into_iter().flatten() {
            let Some(name) = node["name"].as_str().map(str::trim) else {
                continue;
            };

            let slug = name.slug_with("_");

            let studio = Studio::first_or_create(Studio::name.eq(name), create!(Studio { name: name, slug })).await?;

            if !AnimeStudio::query()
                .filter(AnimeStudio::anime_id.eq(id) & AnimeStudio::studio_id.eq(studio.id))
                .exists()
                .await?
            {
                AnimeStudio::create().anime_id(id).studio_id(studio.id).await?;

                result.studios += 1;
            }
        }

        tx.commit().await?;

        let has_cover = Image::query()
            .filter(Image::imageable.is(&anime) & Image::facet.eq(ImageFacet::LargeCover))
            .exists()
            .await?;

        if !has_cover && let Some(url) = media["coverImage"]["extraLarge"].as_str() {
            let cover = async {
                let bytes = storage::image::download_from_url(&client, url).await?;

                UploadImageAction::backfill_anime_cover(id, bytes).await
            }
            .await;

            match cover {
                Ok(Some(image_id)) => {
                    result.cover = true;

                    CreateSmallCoverJob { image_id }.dispatch().await?;
                }
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(id, %error, "Anime cover backfill failed");
                    result
                        .warnings
                        .push("Could not backfill the large cover from AniList.".into());
                }
            }
        }

        Ok(result)
    }
}

async fn fetch_json(request: RequestBuilder) -> laravel::http::client::reqwest::Result<Value> {
    request.send().await?.error_for_status()?.json().await
}

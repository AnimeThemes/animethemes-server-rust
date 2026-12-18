use async_graphql::InputObject;
use laravel::validation::{Sometimes as LaravelSometimes, Validate};
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::enums::SubmissionStatus;
use crate::enums::content::{AnimeFormat, AnimeSeason};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::Anime;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeInput")]
pub struct SaveAnimeInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub title: Option<AnimeTitleInput>,

    #[validate(min_length(1), max_length(255))]
    pub slug: Option<String>,

    pub season: Sometimes<Option<AnimeSeason>>,

    #[validate(min_value(1900), max_value(2100))]
    pub year: Sometimes<Option<i32>>,

    pub format: Sometimes<Option<AnimeFormat>>,

    #[validate(min_length(1), max_length(5000))]
    pub synopsis: Sometimes<Option<String>>,

    // Submission
    pub submission_sources: Option<String>,
    pub submission_id: Option<u64>,
    pub moderator_notes: Option<String>,
    pub status: Option<SubmissionStatus>,
}

#[derive(InputObject, Validate, Default, Deserialize)]
#[graphql(name = "AnimeTitleInput")]
pub struct AnimeTitleInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(min_length(1), max_length(255))]
    pub romaji: Option<String>,

    #[validate(min_length(1), max_length(255))]
    pub english: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(255))]
    pub native: Sometimes<Option<String>>,
}

pub struct SaveAnimeAction;

impl SaveAnimeAction {
    pub async fn save(anime: Option<Anime>, mut input: SaveAnimeInput, _user: &User) -> Result<Anime, AppError> {
        input.id = anime.as_ref().map(|a| a.id);

        if let Some(title) = input.title.as_mut() {
            title.id = input.id;
        }

        input.validate().await.map_err(AppError::from)?;

        let title = input.title.as_ref();

        let values = Anime::create()
            .when_some(title.and_then(|t| t.romaji.as_deref()), |b, v| b.title(v))
            .when_defined(
                title.map_or(Sometimes(LaravelSometimes::Missing), |t| t.english.clone()),
                |b, v| b.title_english(v),
            )
            .when_defined(
                title.map_or(Sometimes(LaravelSometimes::Missing), |t| t.native.clone()),
                |b, v| b.title_native(v),
            )
            .when_some(input.slug, |b, v| b.slug(v))
            .when_defined(input.season, |b, v| b.season(v))
            .when_defined(input.year, |b, v| b.year(v))
            .when_defined(input.format, |b, v| b.format(v))
            .when_defined(input.synopsis, |b, v| b.synopsis(v));

        let anime = match anime {
            Some(anime) => Anime::update_or_create(Anime::id.eq(anime.id), values).await?,
            None => values.await?,
        };

        Ok(anime)
    }

    pub async fn delete(anime: Anime, _user: &User) -> Result<(), AppError> {
        anime.delete().await?;

        Ok(())
    }
}

use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::authorize_submission;
use crate::models::auth::User;
use crate::models::content::{DraftSong, Song};
use crate::policies::content::song::SongPolicy;
use crate::policies::user::submission::SubmissionAnimePolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSongInput")]
pub struct SaveSongInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub title: Option<SongTitleInput>,
}

#[derive(Default, InputObject, Validate, Deserialize)]
#[graphql(name = "SongTitleInput")]
pub struct SongTitleInput {
    #[validate(min_length(1), max_length(255))]
    pub romaji: Option<String>,

    #[validate(min_length(1), max_length(255))]
    pub native: Option<String>,
}

pub struct SaveSongAction;

impl SaveSongAction {
    pub async fn save(id: Option<u64>, mut input: SaveSongInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if !user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Song::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(input: SaveSongInput, user: &User) -> Result<u64, AppError> {
        authorize_submission(user).await?;

        let title = input.title.as_ref();

        let draft = DraftSong::create()
            .title(title.and_then(|value| value.romaji.as_deref()))
            .title_native(title.and_then(|value| value.native.as_deref()))
            .await?;

        Ok(draft.id)
    }

    async fn save_published(song: Option<Song>, input: SaveSongInput, user: &User) -> Result<Song, AppError> {
        user.authorize(SongPolicy::create, ()).await?;

        let title = input.title.as_ref();

        let values = Song::create()
            .when_some(title.and_then(|value| value.romaji.as_deref()), |b, v| b.title(v))
            .when_some(title.and_then(|value| value.native.as_deref()), |b, v| {
                b.title_native(v)
            });

        let song = match song {
            Some(song) => Song::update_or_create(Song::id.eq(song.id), values).await?,
            None => values.await?,
        };

        Ok(song)
    }

    pub async fn delete(song: Song, _user: &User) -> Result<(), AppError> {
        song.delete().await?;

        Ok(())
    }
}

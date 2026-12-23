use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::models::auth::User;
use crate::models::content::{DraftSong, Song, SubmissionChange};
use crate::policies::content::song::SongPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSongInput")]
pub struct SaveSongInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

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

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Song::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Song>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(input: SaveSongInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<Song>(&submission, input.change_id).await?;

        let title = input.title.as_ref();

        let values = DraftSong::create()
            .submission_id(submission.id)
            .when_some(title.and_then(|value| value.romaji.clone()), |b, v| b.title(Some(v)))
            .when_some(title.and_then(|value| value.native.clone()), |b, v| {
                b.title_native(Some(v))
            });

        let draft = match existing.as_ref().and_then(|change| change.song_submission_id) {
            Some(id) => DraftSong::update_or_create(DraftSong::id.eq(id), values).await?,
            None => values.await?,
        };

        save_change::<Song>(
            &submission,
            existing,
            input.id,
            SubmissionChange::create().song_submission_id(Some(draft.id)),
        )
        .await?;

        tx.commit().await?;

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

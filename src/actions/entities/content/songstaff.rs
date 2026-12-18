use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{comparison, submission};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{
    SongStaff, SubmissionAnimeComparison, SubmissionAnimeComparisonType, SubmissionAnimeEdge,
};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSongStaffInput")]
pub struct SaveSongStaffInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub song_id: Option<u64>,
    pub song_submission_id: Option<u64>,

    pub artist_id: Option<u64>,
    pub artist_submission_id: Option<u64>,

    pub member_id: Sometimes<Option<u64>>,
    pub member_submission_id: Option<u64>,

    #[validate(min_length(1), max_length(192))]
    pub role: Option<String>,

    #[validate(min_length(1), max_length(192))]
    pub alias: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(192))]
    pub r#as: Sometimes<Option<String>>,

    pub member_alias: Sometimes<Option<String>>,
    pub member_as: Sometimes<Option<String>>,

    pub relevance: Option<i64>,
}

pub struct SaveSongStaffAction;

impl SaveSongStaffAction {
    pub async fn save(id: Option<u64>, input: SaveSongStaffInput, user: &User) -> Result<u64, AppError> {
        if input.submission_id.is_some() || !user.is_moderator() {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(SongStaff::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(id: Option<u64>, input: SaveSongStaffInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let current = match id {
            Some(id) => Some(SongStaff::find_or_fail(id).await?),
            None => None,
        };

        let song_id = input.song_id.or_else(|| current.as_ref().map(|row| row.song_id));
        let artist_id = input.artist_id.or_else(|| current.as_ref().map(|row| row.artist_id));

        if (song_id.is_none() && input.song_submission_id.is_none())
            || (artist_id.is_none() && input.artist_submission_id.is_none())
        {
            return Err(AppError::ForbiddenWithMessage("A song and artist are required.".into()));
        }

        let edge = comparison(
            &submission,
            SubmissionAnimeComparisonType::SongStaff,
            SubmissionAnimeComparison::create().song_staff_id(id),
            SubmissionAnimeEdge::create()
                .song_id(song_id)
                .song_submission_id(input.song_submission_id)
                .artist_id(artist_id)
                .artist_submission_id(input.artist_submission_id)
                .member_submission_id(input.member_submission_id)
                .role(input.role)
                .relevance(input.relevance)
                .when_defined(input.member_id, |b, v| b.member_id(v))
                .when_defined(input.alias, |b, v| b.alias(v))
                .when_defined(input.r#as, |b, v| b.r#as(v))
                .when_defined(input.member_alias, |b, v| b.member_alias(v))
                .when_defined(input.member_as, |b, v| b.member_as(v)),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        staff: Option<SongStaff>,
        mut input: SaveSongStaffInput,
        _user: &User,
    ) -> Result<SongStaff, AppError> {
        input.id = staff.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = SongStaff::create()
            .when_some(input.song_id, |b, v| b.song_id(v))
            .when_some(input.artist_id, |b, v| b.artist_id(v))
            .when_some(input.role, |b, v| b.role(v))
            .when_some(input.relevance, |b, v| b.relevance(v))
            .when_defined(input.member_id, |b, v| b.member_id(v))
            .when_defined(input.alias, |b, v| b.alias(v))
            .when_defined(input.r#as, |b, v| b.r#as(v))
            .when_defined(input.member_alias, |b, v| b.member_alias(v))
            .when_defined(input.member_as, |b, v| b.member_as(v));

        let staff = match staff {
            Some(staff) => SongStaff::update_or_create(SongStaff::id.eq(staff.id), values).await?,
            None => values.await?,
        };

        Ok(staff)
    }

    pub async fn delete(staff: SongStaff, _user: &User) -> Result<(), AppError> {
        staff.delete().await?;

        Ok(())
    }
}

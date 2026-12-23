use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Artist, ArtistMember, DraftArtist, SubmissionChange};
use crate::policies::content::artist::ArtistPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveArtistMemberInput")]
pub struct SaveArtistMemberInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    #[validate(exists(Artist::id))]
    pub artist_id: Option<u64>,

    #[validate(exists(DraftArtist::id))]
    pub artist_submission_id: Option<u64>,

    #[validate(exists(Artist::id))]
    pub member_id: Option<u64>,

    #[validate(exists(DraftArtist::id))]
    pub member_submission_id: Option<u64>,

    #[validate(min_length(1), max_length(192))]
    pub alias: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(192))]
    pub r#as: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(192))]
    pub notes: Sometimes<Option<String>>,

    #[validate(min_value(1), max_value(1000))]
    pub relevance: Option<i32>,
}

pub struct SaveArtistMemberAction;

impl SaveArtistMemberAction {
    pub async fn save(id: Option<u64>, mut input: SaveArtistMemberInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(
                ArtistMember::query()
                    .with((ArtistMember::artist, ArtistMember::member))
                    .find_or_fail(id)
                    .await?,
            ),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<ArtistMember>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(id: Option<u64>, input: SaveArtistMemberInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        if let Some(id) = id {
            ArtistMember::find_or_fail(id).await?;
        }

        let existing = find_change::<ArtistMember>(&submission, input.change_id).await?;

        let edge = save_change::<ArtistMember>(
            &submission,
            existing,
            id,
            SubmissionChange::create()
                .artist_id(input.artist_id)
                .artist_submission_id(input.artist_submission_id)
                .member_id(input.member_id)
                .member_submission_id(input.member_submission_id)
                .relevance(input.relevance.map(i64::from))
                .when_defined(input.alias, |b, v| b.alias(v))
                .when_defined(input.r#as, |b, v| b.r#as(v))
                .when_defined(input.notes, |b, v| b.notes(v)),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        artistmember: Option<ArtistMember>,
        input: SaveArtistMemberInput,
        user: &User,
    ) -> Result<ArtistMember, AppError> {
        match &artistmember {
            Some(artistmember) => {
                user.authorize(
                    ArtistPolicy::update_member,
                    (&artistmember.artist, &artistmember.member),
                )
                .await?
            }
            None => user.authorize(ArtistPolicy::attach_member, ()).await?,
        }

        let values = ArtistMember::create()
            .when_some(input.artist_id, |b, v| b.artist_id(v))
            .when_some(input.member_id, |b, v| b.member_id(v))
            .when_some(input.relevance, |b, v| b.relevance(v))
            .when_defined(input.alias, |b, v| b.alias(v))
            .when_defined(input.r#as, |b, v| b.r#as(v))
            .when_defined(input.notes, |b, v| b.notes(v));

        let artistmember = match artistmember {
            Some(artistmember) => ArtistMember::update_or_create(ArtistMember::id.eq(artistmember.id), values).await?,
            None => values.await?,
        };

        Ok(artistmember)
    }

    pub async fn delete(artistmember: ArtistMember, _user: &User) -> Result<(), AppError> {
        artistmember.delete().await?;

        Ok(())
    }
}

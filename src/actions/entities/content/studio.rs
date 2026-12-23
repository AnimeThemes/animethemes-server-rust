use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::models::auth::User;
use crate::models::content::{DraftStudio, Studio, SubmissionChange};
use crate::policies::content::studio::StudioPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveStudioInput")]
pub struct SaveStudioInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    #[validate(required_without(id), min_length(1), max_length(192))]
    pub name: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(192))]
    pub slug: Option<String>,
}

pub struct SaveStudioAction;

impl SaveStudioAction {
    pub async fn save(id: Option<u64>, mut input: SaveStudioInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Studio::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Studio>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(input: SaveStudioInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<Studio>(&submission, input.change_id).await?;

        let values = DraftStudio::create()
            .submission_id(submission.id)
            .when_some(input.name, |b, v| b.name(Some(v)))
            .when_some(input.slug, |b, v| b.slug(Some(v)));

        let draft = match existing.as_ref().and_then(|change| change.studio_submission_id) {
            Some(id) => DraftStudio::update_or_create(DraftStudio::id.eq(id), values).await?,
            None => values.await?,
        };

        save_change::<Studio>(
            &submission,
            existing,
            input.id,
            SubmissionChange::create().studio_submission_id(Some(draft.id)),
        )
        .await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(studio: Option<Studio>, input: SaveStudioInput, user: &User) -> Result<Studio, AppError> {
        user.authorize(StudioPolicy::create, ()).await?;

        let values = Studio::create()
            .when_some(input.name, |b, v| b.name(v))
            .when_some(input.slug, |b, v| b.slug(v));

        let studio = match studio {
            Some(studio) => Studio::update_or_create(Studio::id.eq(studio.id), values).await?,
            None => values.await?,
        };

        Ok(studio)
    }

    pub async fn delete(studio: Studio, _user: &User) -> Result<(), AppError> {
        studio.delete().await?;

        Ok(())
    }
}

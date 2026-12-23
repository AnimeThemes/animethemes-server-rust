use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::models::auth::User;
use crate::models::content::{AnimeStudio, DraftStudio, Studio, SubmissionChange};
use crate::policies::content::anime::AnimePolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeStudioInput")]
pub struct SaveAnimeStudioInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    pub anime_id: Option<u64>,

    #[validate(exists(Studio::id))]
    pub studio_id: Option<u64>,

    #[validate(exists(DraftStudio::id))]
    pub studio_submission_id: Option<u64>,
}

pub struct SaveAnimeStudioAction;

impl SaveAnimeStudioAction {
    pub async fn save(id: Option<u64>, mut input: SaveAnimeStudioInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(AnimeStudio::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<AnimeStudio>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(id: Option<u64>, input: SaveAnimeStudioInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<AnimeStudio>(&submission, input.change_id).await?;

        let edge = save_change::<AnimeStudio>(
            &submission,
            existing,
            id,
            SubmissionChange::create()
                .studio_id(input.studio_id)
                .studio_submission_id(input.studio_submission_id),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        animestudio: Option<AnimeStudio>,
        input: SaveAnimeStudioInput,
        user: &User,
    ) -> Result<AnimeStudio, AppError> {
        user.authorize(AnimePolicy::attach_studio, ()).await?;

        let values = AnimeStudio::create()
            .when_some(input.anime_id, |b, v| b.anime_id(v))
            .when_some(input.studio_id, |b, v| b.studio_id(v));

        let model = match animestudio {
            Some(animestudio) => AnimeStudio::update_or_create(AnimeStudio::id.eq(animestudio.id), values).await?,
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(animestudio: AnimeStudio, _user: &User) -> Result<(), AppError> {
        animestudio.delete().await?;

        Ok(())
    }
}

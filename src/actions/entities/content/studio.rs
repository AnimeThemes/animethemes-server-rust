use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::authorize_submission;
use crate::models::auth::User;
use crate::models::content::{DraftStudio, Studio};
use crate::policies::content::studio::StudioPolicy;
use crate::policies::user::submission::SubmissionAnimePolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveStudioInput")]
pub struct SaveStudioInput {
    #[graphql(skip)]
    pub id: Option<u64>,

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

        if !user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Studio::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(input: SaveStudioInput, user: &User) -> Result<u64, AppError> {
        authorize_submission(user).await?;

        let draft = DraftStudio::create()
            .name(input.name.as_deref())
            .slug(input.slug.as_deref())
            .await?;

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

use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::submission;
use crate::models::auth::User;
use crate::models::content::{DraftThemeGroup, ThemeGroup};
use crate::policies::content::themegroup::ThemeGroupPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeGroupInput")]
pub struct SaveThemeGroupInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub draft_id: Option<u64>,

    #[validate(min_length(1), max_length(192))]
    pub name: Option<String>,

    #[validate(min_length(1), max_length(15))]
    pub slug: Option<String>,
}

pub struct SaveThemeGroupAction;

impl SaveThemeGroupAction {
    pub async fn save(id: Option<u64>, mut input: SaveThemeGroupInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(ThemeGroup::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(input: SaveThemeGroupInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let values = DraftThemeGroup::create()
            .submission_id(submission.id)
            .when_some(input.name, |b, v| b.name(Some(v)))
            .when_some(input.slug, |b, v| b.slug(Some(v)));

        let draft = match input.draft_id {
            Some(draft_id) => {
                DraftThemeGroup::query()
                    .filter(DraftThemeGroup::id.eq(draft_id))
                    .filter(DraftThemeGroup::submission_id.eq(submission.id))
                    .first()
                    .await?
                    .ok_or(AppError::NotFound)?;

                DraftThemeGroup::update_or_create(DraftThemeGroup::id.eq(draft_id), values).await?
            }
            None => values.await?,
        };

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(
        group: Option<ThemeGroup>,
        input: SaveThemeGroupInput,
        user: &User,
    ) -> Result<ThemeGroup, AppError> {
        user.authorize(ThemeGroupPolicy::create, ()).await?;

        let values = ThemeGroup::create()
            .when_some(input.name, |b, v| b.name(v))
            .when_some(input.slug, |b, v| b.slug(v));

        let group = match group {
            Some(group) => ThemeGroup::update_or_create(ThemeGroup::id.eq(group.id), values).await?,
            None => values.await?,
        };

        Ok(group)
    }

    pub async fn delete(group: ThemeGroup, _user: &User) -> Result<(), AppError> {
        group.delete().await?;

        Ok(())
    }
}

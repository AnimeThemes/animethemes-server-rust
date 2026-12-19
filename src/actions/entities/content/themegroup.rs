use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::authorize_submission;
use crate::models::auth::User;
use crate::models::content::{DraftThemeGroup, ThemeGroup};
use crate::policies::user::submission::SubmissionAnimePolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeGroupInput")]
pub struct SaveThemeGroupInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(192))]
    pub name: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(15))]
    pub slug: Option<String>,
}

pub struct SaveThemeGroupAction;

impl SaveThemeGroupAction {
    pub async fn save(id: Option<u64>, input: SaveThemeGroupInput, user: &User) -> Result<u64, AppError> {
        if !user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(ThemeGroup::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(_id: Option<u64>, input: SaveThemeGroupInput, user: &User) -> Result<u64, AppError> {
        authorize_submission(user).await?;

        let draft = DraftThemeGroup::create()
            .name(input.name.as_deref())
            .slug(input.slug.as_deref())
            .await?;

        Ok(draft.id)
    }

    async fn save_published(
        group: Option<ThemeGroup>,
        mut input: SaveThemeGroupInput,
        _user: &User,
    ) -> Result<ThemeGroup, AppError> {
        input.id = group.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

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

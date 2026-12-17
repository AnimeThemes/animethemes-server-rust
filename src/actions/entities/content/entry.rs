use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::Entry;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveEntryInput")]
pub struct SaveEntryInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub theme_id: Option<u64>,

    pub submission_theme_id: Option<u64>,

    #[validate(min_length(1), max_length(100))]
    pub episodes: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(500))]
    pub notes: Sometimes<Option<String>>,

    #[validate(required_without(id))]
    pub nsfw: Option<bool>,

    #[validate(required_without(id))]
    pub spoiler: Option<bool>,

    #[validate(required_without(id), min_value(1), max_value(100))]
    pub version: Option<i32>,
}

pub struct SaveEntryAction;

impl SaveEntryAction {
    pub async fn save(entry: Option<Entry>, mut input: SaveEntryInput, _user: &User) -> Result<Entry, AppError> {
        input.id = entry.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Entry::create()
            .when_some(input.theme_id, |b, v| b.theme_id(v))
            .when_some(input.spoiler, |b, v| b.spoiler(v))
            .when_some(input.nsfw, |b, v| b.nsfw(v))
            .when_some(input.version, |b, v| b.version(v))
            .when_defined(input.episodes, |b, v| b.episodes(v))
            .when_defined(input.notes, |b, v| b.notes(v));

        let entry = match entry {
            Some(entry) => Entry::update_or_create(Entry::id.eq(entry.id), values).await?,
            None => values.await?,
        };

        Ok(entry)
    }

    pub async fn delete(entry: Entry, _user: &User) -> Result<(), AppError> {
        entry.delete().await?;

        Ok(())
    }
}

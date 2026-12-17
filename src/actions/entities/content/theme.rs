use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::enums::content::ThemeType;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::Theme;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeInput")]
pub struct SaveThemeInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub anime_id: Option<u64>,

    pub submission_anime_id: Option<u64>,

    #[validate(required_without(id))]
    pub r#type: Option<ThemeType>,

    #[validate(min_value(1), max_value(99))]
    pub sequence: Sometimes<Option<i32>>,

    pub slug: Option<String>,

    pub group_id: Sometimes<Option<u64>>,

    pub submission_group_id: Option<u64>,

    pub song_id: Sometimes<Option<u64>>,

    pub submission_song_id: Option<u64>,
}

pub struct SaveThemeAction;

impl SaveThemeAction {
    pub async fn save(theme: Option<Theme>, mut input: SaveThemeInput, _user: &User) -> Result<Theme, AppError> {
        input.id = theme.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Theme::create()
            .when_some(input.anime_id, |b, v| b.anime_id(v))
            .when_some(input.r#type, |b, v| b.r#type(v))
            .when_some(input.slug, |b, v| b.slug(v))
            .when_defined(input.sequence, |b, v| b.sequence(v))
            .when_defined(input.group_id, |b, v| b.group_id(v))
            .when_defined(input.song_id, |b, v| b.song_id(v));

        let theme = match theme {
            Some(theme) => Theme::update_or_create(Theme::id.eq(theme.id), values).await?,
            None => values.await?,
        };

        Ok(theme)
    }

    pub async fn delete(theme: Theme, _user: &User) -> Result<(), AppError> {
        theme.delete().await?;

        Ok(())
    }
}

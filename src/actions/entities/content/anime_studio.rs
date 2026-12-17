use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::models::content::AnimeStudio;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeStudioInput")]
pub struct SaveAnimeStudioInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub anime_id: Option<u64>,

    pub submission_anime_id: Option<u64>,

    #[validate(required_without(id))]
    pub studio_id: Option<u64>,

    pub submission_studio_id: Option<u64>,
}

pub struct SaveAnimeStudioAction;

impl SaveAnimeStudioAction {
    pub async fn save(
        animestudio: Option<AnimeStudio>,
        mut input: SaveAnimeStudioInput,
        _user: &User,
    ) -> Result<AnimeStudio, AppError> {
        input.id = animestudio.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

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

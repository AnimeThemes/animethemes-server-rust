use async_graphql::{InputObject, OneofObject};
use laravel::validation::__private::{Decoded, Project, ProjectContext, project_json};
use laravel::validation::{InputValue, Validate};
use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Anime, Artist, Synonym};

#[derive(OneofObject, Copy, Clone, Serialize, Deserialize)]
pub enum SynonymableType {
    Anime(u64),
    Artist(u64),
}

impl Project for SynonymableType {
    fn project<'a>(&'a self, _raw: Option<&'a InputValue>, _ctx: &ProjectContext) -> Decoded<'a> {
        project_json(self)
    }
}

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSynonymInput")]
pub struct SaveSynonymInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub entity: Option<SynonymableType>,

    pub submission_entity: Option<SynonymableType>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub text: Option<String>,

    #[validate(min_length(1), max_length(50))]
    pub language: Sometimes<Option<String>>,
}

pub struct SaveSynonymAction;

impl SaveSynonymAction {
    pub async fn save(
        synonym: Option<Synonym>,
        mut input: SaveSynonymInput,
        _user: &User,
    ) -> Result<Synonym, AppError> {
        input.id = synonym.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Synonym::create()
            .when_some(input.text, |b, v| b.text(v))
            .when_defined(input.language, |b, v| b.language(v));

        let values = match input.entity {
            Some(SynonymableType::Anime(id)) => {
                let anime = Anime::find_or_fail(id).await?;
                values.synonymable(&anime)
            }
            Some(SynonymableType::Artist(id)) => {
                let artist = Artist::find_or_fail(id).await?;
                values.synonymable(&artist)
            }
            None => values,
        };

        let synonym = match synonym {
            Some(synonym) => Synonym::update_or_create(Synonym::id.eq(synonym.id), values).await?,
            None => values.await?,
        };

        Ok(synonym)
    }

    pub async fn delete(synonym: Synonym, _user: &User) -> Result<(), AppError> {
        synonym.delete().await?;

        Ok(())
    }
}

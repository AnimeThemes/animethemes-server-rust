use async_graphql::{InputObject, OneofObject};
use laravel::validation::__private::{Decoded, Project, ProjectContext, project_json};
use laravel::validation::{InputValue, Validate};
use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::enums::content::ResourceSite;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Anime, Artist, Entry, Resource, Song, Studio};

#[derive(OneofObject, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResourceableType {
    Anime(u64),
    Artist(u64),
    Entry(u64),
    Song(u64),
    Studio(u64),
}

impl Project for ResourceableType {
    fn project<'a>(&'a self, _raw: Option<&'a InputValue>, _ctx: &ProjectContext) -> Decoded<'a> {
        project_json(self)
    }
}

#[derive(InputObject, Validate)]
#[graphql(name = "SaveResourceInput")]
pub struct SaveResourceInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub entity: Option<ResourceableType>,

    pub submission_entity: Option<ResourceableType>,

    pub external_id: Sometimes<Option<i32>>,

    #[validate(required_without(id))]
    pub link: Option<String>,

    #[validate(required_without(id))]
    pub site: Option<ResourceSite>,

    #[validate(min_length(1), max_length(50))]
    pub r#as: Sometimes<Option<String>>,
}

pub struct SaveResourceAction;

impl SaveResourceAction {
    pub async fn save(
        resource: Option<Resource>,
        mut input: SaveResourceInput,
        _user: &User,
    ) -> Result<Resource, AppError> {
        input.id = resource.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Resource::create()
            .when_some(input.link, |b, v| b.link(v))
            .when_some(input.site, |b, v| b.site(v))
            .when_defined(input.external_id, |b, v| b.external_id(v))
            .when_defined(input.r#as, |b, v| b.r#as(v));

        let values = match input.entity {
            Some(ResourceableType::Anime(id)) => {
                let anime = Anime::find_or_fail(id).await?;
                values.resourceable(&anime)
            }
            Some(ResourceableType::Artist(id)) => {
                let artist = Artist::find_or_fail(id).await?;
                values.resourceable(&artist)
            }
            Some(ResourceableType::Entry(id)) => {
                let entry = Entry::find_or_fail(id).await?;
                values.resourceable(&entry)
            }
            Some(ResourceableType::Song(id)) => {
                let song = Song::find_or_fail(id).await?;
                values.resourceable(&song)
            }
            Some(ResourceableType::Studio(id)) => {
                let studio = Studio::find_or_fail(id).await?;
                values.resourceable(&studio)
            }
            None => values,
        };

        let resource = match resource {
            Some(resource) => Resource::update_or_create(Resource::id.eq(resource.id), values).await?,
            None => values.await?,
        };

        Ok(resource)
    }

    pub async fn delete(resource: Resource, _user: &User) -> Result<(), AppError> {
        resource.delete().await?;

        Ok(())
    }
}

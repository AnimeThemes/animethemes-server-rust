use async_graphql::{InputObject, OneofObject};
use laravel::validation::__private::{Decoded, Project, ProjectContext, project_json};
use laravel::validation::{InputValue, Validate};
use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{check_anime, check_linked_draft, comparison, submission};
use crate::enums::content::ResourceSite;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{
    Anime, Artist, DraftResource, Entry, Resource, Song, Studio, SubmissionAnimeComparison,
    SubmissionAnimeComparisonType, SubmissionAnimeEdge, Theme,
};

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

    pub submission_id: Option<u64>,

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
    pub async fn save(id: Option<u64>, input: SaveResourceInput, user: &User) -> Result<u64, AppError> {
        if input.submission_id.is_some() || !user.is_moderator() {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(Resource::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(id: Option<u64>, input: SaveResourceInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let current = match id {
            Some(id) => Some(Resource::find_or_fail(id).await?),
            None => None,
        };

        let owner = current.as_ref().map(|resource| {
            let kind = resource.resourceable_type;
            let id = resource.resourceable_id;
            if kind.is::<Anime>() {
                ResourceableType::Anime(id)
            } else if kind.is::<Artist>() {
                ResourceableType::Artist(id)
            } else if kind.is::<Entry>() {
                ResourceableType::Entry(id)
            } else if kind.is::<Song>() {
                ResourceableType::Song(id)
            } else {
                ResourceableType::Studio(id)
            }
        });

        if let Some(ResourceableType::Anime(id)) = owner {
            check_anime(&submission, Some(id))?;
        }

        if let Some(ResourceableType::Entry(id)) = owner {
            let entry = Entry::find_or_fail(id).await?;
            check_anime(&submission, Some(Theme::find_or_fail(entry.theme_id).await?.anime_id))?;
        }

        let entity = input.entity.or(owner);

        let entry_id = match entity {
            Some(ResourceableType::Entry(id)) => Some(id),
            _ => None,
        };

        let mut edge = SubmissionAnimeEdge::create();

        edge = match entity {
            Some(ResourceableType::Anime(id)) => {
                check_anime(&submission, Some(id))?;
                edge
            }
            Some(ResourceableType::Artist(id)) => edge.artist_id(Some(id)),
            Some(ResourceableType::Entry(id)) => {
                let entry = Entry::find_or_fail(id).await?;
                check_anime(&submission, Some(Theme::find_or_fail(entry.theme_id).await?.anime_id))?;
                edge
            }
            Some(ResourceableType::Song(id)) => edge.song_id(Some(id)),
            Some(ResourceableType::Studio(id)) => edge.studio_id(Some(id)),
            None => edge,
        };
        edge = match input.submission_entity {
            Some(ResourceableType::Anime(id)) => {
                if id != submission.id && Some(id) != submission.anime_submission_id {
                    return Err(AppError::NotFound);
                }
                edge
            }
            Some(ResourceableType::Artist(id)) => edge.artist_submission_id(Some(id)),
            Some(ResourceableType::Entry(id)) => {
                check_linked_draft(
                    &submission,
                    SubmissionAnimeComparisonType::Entry,
                    SubmissionAnimeEdge::entry_submission_id.eq(Some(id)),
                )
                .await?;
                edge.entry_submission_id(Some(id))
            }
            Some(ResourceableType::Song(id)) => edge.song_submission_id(Some(id)),
            Some(ResourceableType::Studio(id)) => edge.studio_submission_id(Some(id)),
            None => edge,
        };

        let draft = DraftResource::create()
            .link(input.link)
            .site(input.site)
            .when_defined(input.external_id, |b, v| b.external_id(v))
            .when_defined(input.r#as, |b, v| b.r#as(v))
            .await?;

        comparison(
            &submission,
            SubmissionAnimeComparisonType::Resource,
            SubmissionAnimeComparison::create().resource_id(id).entry_id(entry_id),
            edge.resource_submission_id(Some(draft.id)),
        )
        .await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(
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

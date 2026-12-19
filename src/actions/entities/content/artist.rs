use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::authorize_submission;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Artist, DraftArtist};
use crate::policies::user::submission::SubmissionAnimePolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveArtistInput")]
pub struct SaveArtistInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub name: Option<ArtistNameInput>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub slug: Option<String>,

    pub information: Sometimes<Option<String>>,
}

#[derive(Default, InputObject, Validate, Deserialize)]
#[graphql(name = "ArtistNameInput")]
pub struct ArtistNameInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub main: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub native: Option<String>,
}

pub struct SaveArtistAction;

impl SaveArtistAction {
    pub async fn save(id: Option<u64>, input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        if !user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Artist::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        authorize_submission(user).await?;

        let name = input.name.as_ref();

        let draft = DraftArtist::create()
            .name(name.and_then(|value| value.main.as_deref()))
            .name_native(name.and_then(|value| value.native.as_deref()))
            .slug(input.slug.as_deref())
            .when_defined(input.information, |b, v| b.information(v))
            .await?;

        Ok(draft.id)
    }

    async fn save_published(
        artist: Option<Artist>,
        mut input: SaveArtistInput,
        _user: &User,
    ) -> Result<Artist, AppError> {
        input.id = artist.as_ref().map(|a| a.id);

        if let Some(name) = input.name.as_mut() {
            name.id = input.id;
        }

        input.validate().await.map_err(AppError::from)?;

        let name = input.name.as_ref();

        let values = Artist::create()
            .when_some(name.and_then(|value| value.main.as_deref()), |b, v| b.name(v))
            .when_some(name.and_then(|value| value.native.as_deref()), |b, v| b.name_native(v))
            .when_some(input.slug, |b, v| b.slug(v))
            .when_defined(input.information, |b, v| b.information(v));

        let artist = match artist {
            Some(artist) => Artist::update_or_create(Artist::id.eq(artist.id), values).await?,
            None => values.await?,
        };

        Ok(artist)
    }

    pub async fn delete(artist: Artist, _user: &User) -> Result<(), AppError> {
        artist.delete().await?;

        Ok(())
    }
}

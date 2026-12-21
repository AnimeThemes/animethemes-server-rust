use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::enums::list::PlaylistVisibility;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::list::Playlist;

#[derive(InputObject, Validate)]
#[graphql(name = "UpdatePlaylistInput")]
pub struct UpdatePlaylistActionParameters {
    #[validate(max_length(192))]
    pub name: Option<String>,

    pub visibility: Option<PlaylistVisibility>,

    #[validate(min_length(1), max_length(1000))]
    pub description: Sometimes<Option<String>>,
}

pub struct UpdatePlaylistAction;

impl UpdatePlaylistAction {
    pub async fn update(
        mut playlist: Playlist,
        input: UpdatePlaylistActionParameters,
        _user: &User,
    ) -> Result<Playlist, AppError> {
        input.validate().await?;

        let mut update = playlist.update();

        if let Some(name) = input.name {
            update = update.name(name);
        }

        if let Some(visibility) = input.visibility {
            update = update.visibility(visibility);
        }

        update = update.when_defined(input.description, |b, v| b.description(v));

        update.await?;

        Ok(playlist)
    }
}

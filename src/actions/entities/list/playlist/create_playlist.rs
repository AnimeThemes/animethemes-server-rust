use async_graphql::InputObject;
use laravel::db;
use laravel::model::create;
use laravel::validation::Validate;

use crate::AppError;
use crate::config::playlists::PlaylistsConfig;
use crate::enums::list::PlaylistVisibility;
use crate::models::auth::{Roles, User};
use crate::models::list::Playlist;
use crate::policies::has_any_role;

#[derive(InputObject, Validate)]
#[graphql(name = "CreatePlaylistInput")]
pub struct CreatePlaylistActionParameters {
    #[validate(
        required.message("The name must be between 1 and 192 characters."),
        max_length(192).message("The name must be between 1 and 192 characters.")
    )]
    pub name: String,

    pub visibility: PlaylistVisibility,

    #[validate(
        filled.message("The description must be between 1 and 1000 characters."),
        max_length(1000).message("The description must be between 1 and 1000 characters.")
    )]
    pub description: Option<String>,

    #[graphql(skip)]
    pub user_id: u64,
}

pub struct CreatePlaylistAction;

impl CreatePlaylistAction {
    pub async fn create(params: CreatePlaylistActionParameters, user: &User) -> Result<Playlist, AppError> {
        params.validate().await?;

        let count = Playlist::query()
            .filter(Playlist::user_id.eq(params.user_id))
            .count()
            .await?;

        let config = laravel::config();
        let config = config.section::<PlaylistsConfig>();

        let max_playlists = config.user_max_playlists;

        if count >= max_playlists && !has_any_role(&user.roles, &[Roles::Admin, Roles::Patron]) {
            return Err(AppError::ForbiddenWithMessage(
                "You have reached the maximum number of playlists".to_string(),
            ));
        }

        let playlist = db::transaction(async |_| {
            let mut playlist = create!(Playlist {
                name: params.name.trim(),
                description: params.description.as_deref().map(|d| d.trim()),
                visibility: params.visibility,
                user_id: params.user_id,
            })
            .await?;

            playlist.refresh().await?;

            Ok(playlist)
        })
        .await?;

        Ok(playlist)
    }
}

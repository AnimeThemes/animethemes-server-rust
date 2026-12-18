use async_graphql::{ComplexObject, Context, Result, SimpleObject};

use crate::graphql::enums::sort::list::playlist_sort::PlaylistSort;
use crate::graphql::loaders::auth::user::user_playlists::{UserPlaylistsLoader, UserPlaylistsLoaderKey};
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::list::playlist::Playlist;
use crate::models::auth::User as UserModel;

/// Represents an Themes account.
#[derive(Clone, SimpleObject)]
#[graphql(complex)]
pub struct User {
    /// The primary key of the resource
    pub id: u64,
    /// The username of the resource
    pub name: String,
}

impl From<UserModel> for User {
    fn from(model: UserModel) -> Self {
        Self {
            id: model.id,
            name: model.name,
        }
    }
}

#[ComplexObject]
impl User {
    async fn playlists(&self, ctx: &Context<'_>, sort: Option<Vec<PlaylistSort>>) -> Result<Vec<Playlist>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<UserPlaylistsLoader>>();

        let models = loader
            .load_one(UserPlaylistsLoaderKey::new(self.id, sort))
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(Playlist::from).collect())
    }
}

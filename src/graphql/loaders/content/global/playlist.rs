use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::list::Playlist;

pub struct PlaylistLoader {}

impl Loader<u64> for PlaylistLoader {
    type Value = Playlist;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Playlist::query()
            .filter(Playlist::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Artist, DraftArtist};

pub struct ArtistLoader {}

impl Loader<u64> for ArtistLoader {
    type Value = Artist;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Artist::query()
            .filter(Artist::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftArtistLoader {}

impl Loader<u64> for DraftArtistLoader {
    type Value = DraftArtist;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftArtist::query()
            .filter(DraftArtist::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

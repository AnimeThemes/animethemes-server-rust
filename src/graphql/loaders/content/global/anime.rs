use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Anime, DraftAnime};

pub struct AnimeLoader {}

impl Loader<u64> for AnimeLoader {
    type Value = Anime;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Anime::query()
            .filter(Anime::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftAnimeLoader {}

impl Loader<u64> for DraftAnimeLoader {
    type Value = DraftAnime;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftAnime::query()
            .filter(DraftAnime::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

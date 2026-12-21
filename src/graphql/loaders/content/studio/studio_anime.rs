use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Anime, AnimeStudio};

pub struct StudioAnimeLoader {}

impl Loader<u64> for StudioAnimeLoader {
    type Value = Vec<(AnimeStudio, Anime)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = AnimeStudio::query()
            .filter(AnimeStudio::studio_id.is_in(keys.to_vec()))
            .with(AnimeStudio::anime)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.anime).clone();

            result.entry(pivot.studio_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{AnimeStudio, Studio};

pub struct AnimeStudiosLoader {}

impl Loader<u64> for AnimeStudiosLoader {
    type Value = Vec<(AnimeStudio, Studio)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = AnimeStudio::query()
            .filter(AnimeStudio::anime_id.is_in(keys))
            .with(AnimeStudio::studio)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.studio).clone();

            result.entry(pivot.anime_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

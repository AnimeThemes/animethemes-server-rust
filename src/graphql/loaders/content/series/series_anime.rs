use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Anime, AnimeSeries};

pub struct SeriesAnimeLoader {}

impl Loader<u64> for SeriesAnimeLoader {
    type Value = Vec<(AnimeSeries, Anime)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = AnimeSeries::query()
            .filter(AnimeSeries::series_id.is_in(keys.to_vec()))
            .with(AnimeSeries::anime)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.anime).clone();

            result.entry(pivot.series_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

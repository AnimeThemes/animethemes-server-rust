use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{AnimeSeries, Series};

pub struct AnimeSeriesLoader {}

impl Loader<u64> for AnimeSeriesLoader {
    type Value = Vec<(AnimeSeries, Series)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = AnimeSeries::query()
            .filter(AnimeSeries::anime_id.is_in(keys.to_vec()))
            .with(AnimeSeries::series)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.series).clone();

            result.entry(pivot.anime_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

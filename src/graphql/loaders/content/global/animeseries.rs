use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::AnimeSeries;

pub struct AnimeSeriesModelLoader {}

impl Loader<u64> for AnimeSeriesModelLoader {
    type Value = AnimeSeries;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = AnimeSeries::query()
            .filter(AnimeSeries::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

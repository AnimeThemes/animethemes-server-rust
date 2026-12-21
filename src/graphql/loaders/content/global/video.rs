use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Video;

pub struct VideoLoader {}

impl Loader<u64> for VideoLoader {
    type Value = Video;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Video::query()
            .filter(Video::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

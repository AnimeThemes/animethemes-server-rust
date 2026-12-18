use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::AnimeStudio;

pub struct AnimeStudioModelLoader {}

impl Loader<u64> for AnimeStudioModelLoader {
    type Value = AnimeStudio;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = AnimeStudio::query()
            .filter(AnimeStudio::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

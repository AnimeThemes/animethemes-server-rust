use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Audio;

pub struct AudioLoader {}

impl Loader<u64> for AudioLoader {
    type Value = Audio;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Audio::query()
            .filter(Audio::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

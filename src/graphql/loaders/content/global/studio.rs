use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftStudio, Studio};

pub struct StudioLoader {}

impl Loader<u64> for StudioLoader {
    type Value = Studio;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Studio::query()
            .filter(Studio::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftStudioLoader {}

impl Loader<u64> for DraftStudioLoader {
    type Value = DraftStudio;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftStudio::query()
            .filter(DraftStudio::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

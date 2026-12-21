use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftResource, Resource};

pub struct ResourceLoader {}

impl Loader<u64> for ResourceLoader {
    type Value = Resource;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Resource::query()
            .filter(Resource::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftResourceLoader {}

impl Loader<u64> for DraftResourceLoader {
    type Value = DraftResource;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftResource::query()
            .filter(DraftResource::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

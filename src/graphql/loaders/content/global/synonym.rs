use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftSynonym, Synonym};

pub struct SynonymLoader {}

impl Loader<u64> for SynonymLoader {
    type Value = Synonym;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Synonym::query()
            .filter(Synonym::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftSynonymLoader {}

impl Loader<u64> for DraftSynonymLoader {
    type Value = DraftSynonym;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftSynonym::query()
            .filter(DraftSynonym::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

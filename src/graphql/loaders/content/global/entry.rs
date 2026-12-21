use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftEntry, Entry};

pub struct EntryLoader {}

impl Loader<u64> for EntryLoader {
    type Value = Entry;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Entry::query()
            .filter(Entry::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftEntryLoader {}

impl Loader<u64> for DraftEntryLoader {
    type Value = DraftEntry;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftEntry::query()
            .filter(DraftEntry::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

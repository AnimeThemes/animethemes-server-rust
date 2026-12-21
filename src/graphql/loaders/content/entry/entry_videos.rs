use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{EntryVideo, Video};

pub struct EntryVideosLoader {}

impl Loader<u64> for EntryVideosLoader {
    type Value = Vec<(EntryVideo, Video)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = EntryVideo::query()
            .filter(EntryVideo::entry_id.is_in(keys))
            .with(EntryVideo::video)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.video).clone();

            result.entry(pivot.entry_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

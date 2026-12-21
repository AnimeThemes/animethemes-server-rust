use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Entry, EntryVideo};

pub struct VideoThemeEntriesLoader {}

impl Loader<u64> for VideoThemeEntriesLoader {
    type Value = Vec<(EntryVideo, Entry)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = EntryVideo::query()
            .filter(EntryVideo::video_id.is_in(keys))
            .with(EntryVideo::entry)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.entry).clone();

            result.entry(pivot.video_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

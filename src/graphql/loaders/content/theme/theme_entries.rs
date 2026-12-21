use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Entry;

pub struct ThemeEntriesLoader {}

impl Loader<u64> for ThemeEntriesLoader {
    type Value = Vec<Entry>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Entry::query().filter(Entry::theme_id.is_in(keys)).get().await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.theme_id).or_default().push(model);
        }

        Ok(result)
    }
}

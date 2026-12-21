use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::Theme;

pub struct SongThemesLoader {}

impl Loader<u64> for SongThemesLoader {
    type Value = Vec<Theme>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Theme::query().filter(Theme::song_id.is_in(keys)).get().await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.song_id.unwrap()).or_default().push(model);
        }

        Ok(result)
    }
}

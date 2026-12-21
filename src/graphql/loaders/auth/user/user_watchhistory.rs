use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::user::WatchHistory;

pub struct UserWatchHistoryLoader {}

impl Loader<u64> for UserWatchHistoryLoader {
    type Value = Vec<WatchHistory>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = WatchHistory::query()
            .filter(WatchHistory::user_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.user_id).or_default().push(model);
        }

        Ok(result)
    }
}

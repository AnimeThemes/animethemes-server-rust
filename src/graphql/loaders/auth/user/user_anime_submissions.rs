use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::SubmissionAnime;

pub struct UserAnimeSubmissionsLoader {}

impl Loader<u64> for UserAnimeSubmissionsLoader {
    type Value = Vec<SubmissionAnime>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = SubmissionAnime::query()
            .filter(SubmissionAnime::user_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.user_id.unwrap_or_default()).or_default().push(model);
        }

        Ok(result)
    }
}

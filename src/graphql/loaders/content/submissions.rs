use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::graphql::loaders::group_by_query;
use crate::models::content::{SubmissionAnimeComparison, SubmissionAnimeComparisonType, SubmissionAnimeEdge};

pub struct AnimeSubmissionComparisonLoader {}

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct AnimeSubmissionComparisonLoaderKey {
    pub key: u64,
    pub r#type: SubmissionAnimeComparisonType,
}

impl Loader<AnimeSubmissionComparisonLoaderKey> for AnimeSubmissionComparisonLoader {
    type Value = Vec<SubmissionAnimeComparison>;
    type Error = laravel::Error;

    async fn load(
        &self,
        keys: &[AnimeSubmissionComparisonLoaderKey],
    ) -> Result<HashMap<AnimeSubmissionComparisonLoaderKey, Self::Value>, Self::Error> {
        let groups = group_by_query(keys, |key| key.r#type.clone());

        let mut result: HashMap<AnimeSubmissionComparisonLoaderKey, Self::Value> =
            keys.iter().cloned().map(|key| (key, Vec::new())).collect();

        for (r#type, group_keys) in groups {
            let ids = group_keys.iter().map(|key| key.key).collect::<Vec<_>>();

            let models = SubmissionAnimeComparison::query()
                .filter(SubmissionAnimeComparison::submission_anime_id.is_in(ids))
                .filter(SubmissionAnimeComparison::r#type.eq(r#type))
                .get()
                .await?;

            let keys_by_id: HashMap<u64, &AnimeSubmissionComparisonLoaderKey> =
                group_keys.into_iter().map(|key| (key.key, key)).collect();

            for model in models {
                if let Some(key) = keys_by_id.get(&model.submission_anime_id).copied() {
                    result
                        .get_mut(key)
                        .expect("loader key must exist in result")
                        .push(model);
                }
            }
        }

        Ok(result)
    }
}

pub struct AnimeSubmissionEdgeLoader;

impl Loader<u64> for AnimeSubmissionEdgeLoader {
    type Value = SubmissionAnimeEdge;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = SubmissionAnimeEdge::query()
            .filter(SubmissionAnimeEdge::comparison_id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.comparison_id, model)).collect())
    }
}

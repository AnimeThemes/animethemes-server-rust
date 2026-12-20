use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::graphql::loaders::group_by_query;
use crate::models::content::{SubmissionComparison, SubmissionComparisonType, SubmissionEdge};

pub struct SubmissionComparisonLoader;

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct SubmissionComparisonLoaderKey {
    pub key: u64,
    pub r#type: SubmissionComparisonType,
}

impl Loader<SubmissionComparisonLoaderKey> for SubmissionComparisonLoader {
    type Value = Vec<SubmissionComparison>;
    type Error = laravel::Error;

    async fn load(
        &self,
        keys: &[SubmissionComparisonLoaderKey],
    ) -> Result<HashMap<SubmissionComparisonLoaderKey, Self::Value>, Self::Error> {
        let groups = group_by_query(keys, |key| key.r#type.clone());

        let mut result: HashMap<SubmissionComparisonLoaderKey, Self::Value> =
            keys.iter().cloned().map(|key| (key, Vec::new())).collect();

        for (r#type, group_keys) in groups {
            let ids = group_keys.iter().map(|key| key.key).collect::<Vec<_>>();

            let models = SubmissionComparison::query()
                .filter(SubmissionComparison::submission_id.is_in(ids))
                .filter(SubmissionComparison::r#type.eq(r#type))
                .get()
                .await?;

            let keys_by_id: HashMap<u64, &SubmissionComparisonLoaderKey> =
                group_keys.into_iter().map(|key| (key.key, key)).collect();

            for model in models {
                if let Some(key) = keys_by_id.get(&model.submission_id).copied() {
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

pub struct SubmissionEdgeLoader;

impl Loader<u64> for SubmissionEdgeLoader {
    type Value = SubmissionEdge;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = SubmissionEdge::query()
            .filter(SubmissionEdge::comparison_id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.comparison_id, model)).collect())
    }
}

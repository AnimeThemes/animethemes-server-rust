use std::collections::HashMap;

use async_graphql::dataloader::Loader;
use laravel::model::MorphType;

use crate::graphql::loaders::group_by_query;
use crate::models::content::{ChangeTarget, SubmissionChange};

pub struct SubmissionChangeLoader;

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct SubmissionChangeLoaderKey {
    pub key: u64,
    pub target_type: MorphType<ChangeTarget>,
}

impl Loader<SubmissionChangeLoaderKey> for SubmissionChangeLoader {
    type Value = Vec<SubmissionChange>;
    type Error = laravel::Error;

    async fn load(
        &self,
        keys: &[SubmissionChangeLoaderKey],
    ) -> Result<HashMap<SubmissionChangeLoaderKey, Self::Value>, Self::Error> {
        let groups = group_by_query(keys, |key| key.target_type);

        let mut result: HashMap<SubmissionChangeLoaderKey, Self::Value> =
            keys.iter().cloned().map(|key| (key, Vec::new())).collect();

        for (target_type, group_keys) in groups {
            let ids = group_keys.iter().map(|key| key.key).collect::<Vec<_>>();

            let models = SubmissionChange::query()
                .filter(SubmissionChange::submission_id.is_in(ids))
                .filter(SubmissionChange::target_type.eq(target_type))
                .get()
                .await?;

            let keys_by_id: HashMap<u64, &SubmissionChangeLoaderKey> =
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

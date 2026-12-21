use std::collections::HashMap;

use async_graphql::dataloader::Loader;
use laravel::db::Builder;

use crate::graphql::enums::sort::GraphQLSort;
use crate::graphql::enums::sort::user::rating_sort::RatingSort;
use crate::graphql::loaders::group_by_query;
use crate::models::user::Rating;

pub struct UserRatingsLoader {}

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct UserRatingsLoaderQuery {
    pub sort: Option<Vec<RatingSort>>,
}

impl UserRatingsLoaderQuery {
    fn sort(&self, mut query: Builder<Rating>) -> Builder<Rating> {
        if let Some(sorts) = &self.sort {
            for sort in sorts {
                query = sort.apply_sort(query);
            }
        }

        query
    }
}

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
pub struct UserRatingsLoaderKey {
    pub key: u64,
    pub query: UserRatingsLoaderQuery,
}

impl Loader<UserRatingsLoaderKey> for UserRatingsLoader {
    type Value = Vec<Rating>;
    type Error = laravel::Error;

    async fn load(
        &self,
        keys: &[UserRatingsLoaderKey],
    ) -> Result<HashMap<UserRatingsLoaderKey, Self::Value>, Self::Error> {
        let groups = group_by_query(keys, |key| key.query.clone());

        let mut result: HashMap<UserRatingsLoaderKey, Self::Value> =
            keys.iter().cloned().map(|key| (key, Vec::new())).collect();

        for (query, group_keys) in groups {
            let ids = group_keys.iter().map(|key| key.key).collect::<Vec<_>>();

            let builder = Rating::query().filter(Rating::user_id.is_in(ids));

            let builder = query.sort(builder);

            let models = builder.get().await?;

            let keys_by_id: HashMap<u64, &UserRatingsLoaderKey> =
                group_keys.into_iter().map(|key| (key.key, key)).collect();

            for model in models {
                if let Some(key) = keys_by_id.get(&model.user_id).copied() {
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

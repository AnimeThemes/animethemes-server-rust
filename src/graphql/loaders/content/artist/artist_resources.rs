use std::collections::HashMap;

use async_graphql::dataloader::Loader;
use laravel::model::MorphType;

use crate::models::content::{Artist, Resource};

pub struct ArtistResourcesLoader {}

impl Loader<u64> for ArtistResourcesLoader {
    type Value = Vec<Resource>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Resource::query()
            .filter(Resource::resourceable_type.eq(MorphType::of::<Artist>()))
            .filter(Resource::resourceable_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.resourceable_id).or_default().push(model);
        }

        Ok(result)
    }
}

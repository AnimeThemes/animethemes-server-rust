use std::collections::HashMap;

use async_graphql::dataloader::Loader;
use laravel::model::MorphType;

use crate::models::content::{Artist, Synonym};

pub struct ArtistSynonymsLoader {}

impl Loader<u64> for ArtistSynonymsLoader {
    type Value = Vec<Synonym>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Synonym::query()
            .filter(Synonym::synonymable_type.eq(MorphType::of::<Artist>()))
            .filter(Synonym::synonymable_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.synonymable_id).or_default().push(model);
        }

        Ok(result)
    }
}

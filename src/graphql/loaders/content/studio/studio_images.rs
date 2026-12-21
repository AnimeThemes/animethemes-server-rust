use std::collections::HashMap;

use async_graphql::dataloader::Loader;
use laravel::model::MorphType;

use crate::models::content::{Image, Studio};

pub struct StudioImagesLoader {}

impl Loader<u64> for StudioImagesLoader {
    type Value = Vec<Image>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Image::query()
            .filter(Image::imageable_type.eq(MorphType::of::<Studio>()))
            .filter(Image::imageable_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result
                .entry(model.imageable_id.unwrap_or_default())
                .or_default()
                .push(model);
        }

        Ok(result)
    }
}

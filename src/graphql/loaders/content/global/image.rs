use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftImage, Image};

pub struct ImageLoader {}

impl Loader<u64> for ImageLoader {
    type Value = Image;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Image::query()
            .filter(Image::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftImageLoader {}

impl Loader<u64> for DraftImageLoader {
    type Value = DraftImage;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftImage::query()
            .filter(DraftImage::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

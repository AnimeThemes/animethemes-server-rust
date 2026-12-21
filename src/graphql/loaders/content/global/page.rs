use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::document::Page;

pub struct PageLoader {}

impl Loader<u64> for PageLoader {
    type Value = Page;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Page::query().filter(Page::id.is_in(keys.iter().copied())).get().await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

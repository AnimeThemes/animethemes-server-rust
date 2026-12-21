use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftThemeGroup, ThemeGroup};

pub struct ThemeGroupLoader {}

impl Loader<u64> for ThemeGroupLoader {
    type Value = ThemeGroup;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = ThemeGroup::query()
            .filter(ThemeGroup::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftThemeGroupLoader {}

impl Loader<u64> for DraftThemeGroupLoader {
    type Value = DraftThemeGroup;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftThemeGroup::query()
            .filter(DraftThemeGroup::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

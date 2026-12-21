use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{DraftTheme, Theme, ThemeStaff};

pub struct ThemeLoader {}

impl Loader<u64> for ThemeLoader {
    type Value = Theme;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Theme::query()
            .filter(Theme::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct DraftThemeLoader {}

impl Loader<u64> for DraftThemeLoader {
    type Value = DraftTheme;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = DraftTheme::query()
            .filter(DraftTheme::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

pub struct ThemeStaffModelLoader {}

impl Loader<u64> for ThemeStaffModelLoader {
    type Value = ThemeStaff;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = ThemeStaff::query()
            .filter(ThemeStaff::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

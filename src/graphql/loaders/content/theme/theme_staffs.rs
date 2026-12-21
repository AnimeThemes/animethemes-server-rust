use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::ThemeStaff;

pub struct ThemeStaffsLoader {}

impl Loader<u64> for ThemeStaffsLoader {
    type Value = Vec<ThemeStaff>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = ThemeStaff::query()
            .filter(ThemeStaff::theme_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.theme_id).or_default().push(model);
        }

        Ok(result)
    }
}

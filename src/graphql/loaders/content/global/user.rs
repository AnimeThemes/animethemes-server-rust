use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::auth::User;

pub struct UserLoader {}

impl Loader<u64> for UserLoader {
    type Value = User;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = User::query().filter(User::id.is_in(keys.iter().copied())).get().await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

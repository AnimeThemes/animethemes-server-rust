use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::auth::{Role, UserRole};

pub struct UserRolesLoader {}

impl Loader<u64> for UserRolesLoader {
    type Value = Vec<Role>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let roles = UserRole::query()
            .filter(UserRole::user_id.is_in(keys))
            .with(UserRole::role)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in roles {
            let model = (*pivot.role).clone();

            result.entry(pivot.user_id).or_default().push(model);
        }

        Ok(result)
    }
}

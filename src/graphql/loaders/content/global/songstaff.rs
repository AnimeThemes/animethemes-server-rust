use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::SongStaff;

pub struct SongStaffLoader {}

impl Loader<u64> for SongStaffLoader {
    type Value = SongStaff;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = SongStaff::query()
            .filter(SongStaff::id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.id, model)).collect())
    }
}

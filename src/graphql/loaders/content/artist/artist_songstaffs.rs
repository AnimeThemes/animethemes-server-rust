use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::SongStaff;

pub struct ArtistSongStaffsLoader {}

impl Loader<u64> for ArtistSongStaffsLoader {
    type Value = Vec<SongStaff>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = SongStaff::query()
            .filter(SongStaff::artist_id.is_in(keys))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.artist_id).or_default().push(model);
        }

        Ok(result)
    }
}

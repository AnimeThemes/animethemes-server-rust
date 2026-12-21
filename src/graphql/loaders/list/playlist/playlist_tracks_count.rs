use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::list::Track;

pub struct PlaylistTracksCountLoader {}

impl Loader<u64> for PlaylistTracksCountLoader {
    type Value = i64;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Track::query()
            .select_column(Track::playlist_id)
            .add_select([Track::id.count().alias("count")])
            .filter(Track::playlist_id.is_in(keys.to_vec()))
            .group_by([Track::playlist_id])
            .get::<(u64, i64)>()
            .await?;

        Ok(models.into_iter().collect())
    }
}

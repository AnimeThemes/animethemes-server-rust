use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::enums::list::PlaylistVisibility;
use crate::models::list::{Playlist, Track};

pub struct VideoTracksLoader {}

impl Loader<u64> for VideoTracksLoader {
    type Value = Vec<Track>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = Track::query()
            .filter(Track::video_id.is_in(keys))
            .has_where(Track::playlist, Playlist::visibility.eq(PlaylistVisibility::Public))
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for model in models {
            result.entry(model.video_id.unwrap()).or_default().push(model);
        }

        Ok(result)
    }
}

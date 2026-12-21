use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::VideoScript;

pub struct VideoScriptLoader {}

impl Loader<u64> for VideoScriptLoader {
    type Value = VideoScript;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let models = VideoScript::query()
            .filter(VideoScript::video_id.is_in(keys.iter().copied()))
            .get()
            .await?;

        Ok(models.into_iter().map(|model| (model.video_id, model)).collect())
    }
}

use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Artist, ArtistMember};

pub struct ArtistGroupsLoader {}

impl Loader<u64> for ArtistGroupsLoader {
    type Value = Vec<(ArtistMember, Artist)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = ArtistMember::query()
            .filter(ArtistMember::member_id.is_in(keys))
            .with(ArtistMember::artist)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.artist).clone();

            result.entry(pivot.member_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

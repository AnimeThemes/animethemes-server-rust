use std::collections::HashMap;

use async_graphql::dataloader::Loader;

use crate::models::content::{Artist, ArtistMember};

pub struct ArtistMembersLoader {}

impl Loader<u64> for ArtistMembersLoader {
    type Value = Vec<(ArtistMember, Artist)>;
    type Error = laravel::Error;

    async fn load(&self, keys: &[u64]) -> Result<HashMap<u64, Self::Value>, Self::Error> {
        let rows = ArtistMember::query()
            .filter(ArtistMember::artist_id.is_in(keys))
            .with(ArtistMember::member)
            .get()
            .await?;

        let mut result: HashMap<u64, Self::Value> = HashMap::new();

        for pivot in rows {
            let model = (*pivot.member).clone();

            result.entry(pivot.artist_id).or_default().push((pivot, model));
        }

        Ok(result)
    }
}

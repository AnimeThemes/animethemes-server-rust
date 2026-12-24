use async_graphql::{ComplexObject, Context, SimpleObject};

use crate::Result;
use crate::graphql::loaders::content::global::artist::ArtistLoader;
use crate::graphql::loaders::content::global::song::SongLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::artist::Artist;
use crate::graphql::types::content::song::Song;
use crate::models::content::SongStaff as SongStaffModel;

/// Represents the link between a song and an artist or group.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct SongStaff {
    /// The primary key of the resource
    pub id: u64,
    #[graphql(skip)]
    pub song_id: u64,
    #[graphql(skip)]
    pub artist_id: u64,
    #[graphql(skip)]
    pub member_id: Option<u64>,
    /// The alias the artist is using for this staff
    pub alias: Option<String>,
    /// The character the artist is performing as
    pub r#as: Option<String>,
    /// The alias the member is using for this staff
    pub member_alias: Option<String>,
    /// The character the member is performing as
    pub member_as: Option<String>,
    /// Used to determine the relevance order of artists in staffs
    pub relevance: i64,
    /// The role the artist is performing
    pub role: String,
}

#[ComplexObject]
impl SongStaff {
    async fn artist(&self, ctx: &Context<'_>) -> Result<Artist> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        let artist = loader.load_one(self.artist_id).await?.ok_or("Artist not found")?;

        Ok(artist.into())
    }

    async fn member(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(member_id) = self.member_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(member_id).await?.map(Into::into))
    }

    async fn song(&self, ctx: &Context<'_>) -> Result<Song> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SongLoader>>();

        let song = loader.load_one(self.song_id).await?.ok_or("Song not found")?;

        Ok(song.into())
    }
}

impl From<SongStaffModel> for SongStaff {
    fn from(model: SongStaffModel) -> Self {
        Self {
            id: model.id,
            song_id: model.song_id,
            artist_id: model.artist_id,
            member_id: model.member_id,
            alias: model.alias,
            r#as: model.r#as,
            member_alias: model.member_alias,
            member_as: model.member_as,
            relevance: model.relevance,
            role: model.role,
        }
    }
}

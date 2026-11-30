use async_graphql::connection::{ConnectionNameType, EdgeNameType};
use async_graphql::dataloader::DataLoader;
use async_graphql::{ComplexObject, Context, OutputType, Result, SimpleObject};

use crate::entities::content::artist_members;
use crate::graphql::loaders::content::global::artist::ArtistLoader;
use crate::graphql::types::content::artist::Artist;
use crate::graphql::utils::format_datetime;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct ArtistMemberEdgeFields {
    /// Used to distinguish member by alias
    pub alias: Option<String>,
    /// Used to distinguish member by character
    pub r#as: Option<String>,
    /// Used to extra annotation, like member role
    pub notes: Option<String>,
    /// Used to determine the relevance order of members in group
    pub relevance: i32,

    #[graphql(skip)]
    pub created_at: time::OffsetDateTime,
    #[graphql(skip)]
    pub updated_at: time::OffsetDateTime,
}

#[ComplexObject]
impl ArtistMemberEdgeFields {
    /// The date that the resource was created
    async fn created_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    /// The date that the resource was updated
    async fn updated_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<String> {
        format_datetime(&self.updated_at, &format)
    }
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct ArtistMember {
    pub id: u64,
    #[graphql(skip)]
    pub artist_id: u64,
    #[graphql(skip)]
    pub member_id: u64,
}

#[ComplexObject]
impl ArtistMember {
    async fn artist(&self, ctx: &Context<'_>) -> Result<Artist> {
        let loader = ctx.data_unchecked::<DataLoader<ArtistLoader>>();

        let model = loader
            .load_one(self.artist_id)
            .await?
            .ok_or("Artist not found")?;

        Ok(model.into())
    }

    async fn member(&self, ctx: &Context<'_>) -> Result<Artist> {
        let loader = ctx.data_unchecked::<DataLoader<ArtistLoader>>();

        let model = loader
            .load_one(self.member_id)
            .await?
            .ok_or("Member not found")?;

        Ok(model.into())
    }
}

impl From<artist_members::Model> for ArtistMember {
    fn from(model: artist_members::Model) -> Self {
        Self {
            id: model.id,
            artist_id: model.artist_id,
            member_id: model.member_id,
        }
    }
}

pub struct ArtistMemberEdge;

impl EdgeNameType for ArtistMemberEdge {
    fn type_name<T: OutputType>() -> String {
        "ArtistMemberEdge".to_string()
    }
}

pub struct ArtistMemberConnection;

impl ConnectionNameType for ArtistMemberConnection {
    fn type_name<T: OutputType>() -> String {
        "ArtistMemberConnection".to_string()
    }
}

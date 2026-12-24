use async_graphql::connection::{ConnectionNameType, EdgeNameType};
use async_graphql::{ComplexObject, Context, OutputType, SimpleObject};
use laravel::time::Timestamp;

use crate::Result;
use crate::graphql::loaders::content::global::artist::ArtistLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::artist::Artist;
use crate::graphql::utils::format_datetime;
use crate::models::content::ArtistMember as ArtistMemberModel;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct ArtistMemberEdgeFields {
    pub id: u64,
    /// Used to distinguish member by alias
    pub alias: Option<String>,
    /// Used to distinguish member by character
    pub r#as: Option<String>,
    /// Used to extra annotation, like member role
    pub notes: Option<String>,
    /// Used to determine the relevance order of members in group
    pub relevance: i32,

    #[graphql(skip)]
    pub created_at: Timestamp,
    #[graphql(skip)]
    pub updated_at: Timestamp,
}

#[ComplexObject]
impl ArtistMemberEdgeFields {
    /// The date that the resource was created
    async fn created_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    /// The date that the resource was updated
    async fn updated_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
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
    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub notes: Option<String>,
    pub relevance: i32,
}

#[ComplexObject]
impl ArtistMember {
    async fn artist(&self, ctx: &Context<'_>) -> Result<Artist> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        let model = loader.load_one(self.artist_id).await?.ok_or("Artist not found")?;

        Ok(model.into())
    }

    async fn member(&self, ctx: &Context<'_>) -> Result<Artist> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        let model = loader.load_one(self.member_id).await?.ok_or("Member not found")?;

        Ok(model.into())
    }
}

impl From<ArtistMemberModel> for ArtistMember {
    fn from(model: ArtistMemberModel) -> Self {
        Self {
            id: model.id,
            artist_id: model.artist_id,
            member_id: model.member_id,
            alias: model.alias.clone(),
            r#as: model.r#as.clone(),
            notes: model.notes.clone(),
            relevance: model.relevance,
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

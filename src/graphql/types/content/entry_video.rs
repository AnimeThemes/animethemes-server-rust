use async_graphql::connection::{ConnectionNameType, EdgeNameType};
use async_graphql::{ComplexObject, OutputType, Result, SimpleObject};

use crate::graphql::utils::format_datetime;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct EntryVideoEdgeFields {
    pub id: u64,
    #[graphql(skip)]
    pub created_at: time::OffsetDateTime,
    #[graphql(skip)]
    pub updated_at: time::OffsetDateTime,
}

#[ComplexObject]
impl EntryVideoEdgeFields {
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

pub struct EntryVideoEdge;

impl EdgeNameType for EntryVideoEdge {
    fn type_name<T: OutputType>() -> String {
        "EntryVideoEdge".to_string()
    }
}

pub struct EntryVideoConnection;

impl ConnectionNameType for EntryVideoConnection {
    fn type_name<T: OutputType>() -> String {
        "EntryVideoConnection".to_string()
    }
}

pub struct VideoEntryEdge;

impl EdgeNameType for VideoEntryEdge {
    fn type_name<T: OutputType>() -> String {
        "VideoEntryEdge".to_string()
    }
}

pub struct VideoEntryConnection;

impl ConnectionNameType for VideoEntryConnection {
    fn type_name<T: OutputType>() -> String {
        "VideoEntryConnection".to_string()
    }
}

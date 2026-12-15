use async_graphql::Enum;
use laravel::db::{Decode, Row, Value};
use serde::{Deserialize, Serialize};

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum PageRoleType {
    Viewer = 0,

    Editor = 1,
}

impl Decode for PageRoleType {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::Viewer),
            1 => Ok(Self::Editor),
            value => Err(laravel::Error::msg(format!("Invalid PageRoleType: {value}"))),
        }
    }
}

impl TryFrom<i32> for PageRoleType {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Viewer),
            1 => Ok(Self::Editor),
            _ => Err(value),
        }
    }
}

impl From<PageRoleType> for Value<'_> {
    fn from(value: PageRoleType) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&PageRoleType> for Value<'_> {
    fn from(value: &PageRoleType) -> Self {
        (*value).into()
    }
}

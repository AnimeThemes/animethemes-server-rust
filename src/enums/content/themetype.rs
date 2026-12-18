use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum ThemeType {
    /// Opening
    OP = 0,

    /// Ending
    ED = 1,

    /// Insert Song
    IN = 2,
}

impl_enum_project!(ThemeType, OP, ED, IN,);

impl Decode for ThemeType {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::OP),
            1 => Ok(Self::ED),
            2 => Ok(Self::IN),
            value => Err(laravel::Error::msg(format!("Invalid ThemeType: {value}"))),
        }
    }
}

impl TryFrom<i32> for ThemeType {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::OP),
            1 => Ok(Self::ED),
            2 => Ok(Self::IN),
            _ => Err(value),
        }
    }
}

impl From<ThemeType> for Value<'_> {
    fn from(value: ThemeType) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&ThemeType> for Value<'_> {
    fn from(value: &ThemeType) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for ThemeType {
    fn localize(&self) -> &str {
        match self {
            ThemeType::OP => "OP",
            ThemeType::ED => "ED",
            ThemeType::IN => "IN",
        }
    }
}

impl Nullable for ThemeType {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

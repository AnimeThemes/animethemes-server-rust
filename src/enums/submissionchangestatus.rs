use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum SubmissionChangeStatus {
    Pending = 0,
    Rejected = 1,
    PartiallyAccepted = 2,
    Accepted = 3,
}

impl_enum_project!(SubmissionChangeStatus, Pending, Rejected, PartiallyAccepted, Accepted,);

impl Decode for SubmissionChangeStatus {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::Pending),
            1 => Ok(Self::Rejected),
            2 => Ok(Self::PartiallyAccepted),
            3 => Ok(Self::Accepted),
            value => Err(laravel::Error::msg(format!("Invalid SubmissionChangeStatus: {value}"))),
        }
    }
}

impl TryFrom<i32> for SubmissionChangeStatus {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Pending),
            1 => Ok(Self::Rejected),
            2 => Ok(Self::PartiallyAccepted),
            3 => Ok(Self::Accepted),
            _ => Err(value),
        }
    }
}

impl From<SubmissionChangeStatus> for Value<'_> {
    fn from(value: SubmissionChangeStatus) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&SubmissionChangeStatus> for Value<'_> {
    fn from(value: &SubmissionChangeStatus) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for SubmissionChangeStatus {
    fn localize(&self) -> &str {
        match self {
            SubmissionChangeStatus::Pending => "Pending",
            SubmissionChangeStatus::Rejected => "Rejected",
            SubmissionChangeStatus::PartiallyAccepted => "Partially Accepted",
            SubmissionChangeStatus::Accepted => "Accepted",
        }
    }
}

impl Nullable for SubmissionChangeStatus {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

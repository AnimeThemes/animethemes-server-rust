use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum SubmissionStatus {
    Pending = 0,
    Rejected = 1,
    PartiallyAccepted = 2,
    Accepted = 3,
    Locked = 4,
}

impl SubmissionStatus {
    pub fn is_finished(self) -> bool {
        matches!(self, Self::Rejected | Self::PartiallyAccepted | Self::Accepted)
    }
}

impl_enum_project!(SubmissionStatus, Pending, Rejected, PartiallyAccepted, Accepted, Locked,);

impl Decode for SubmissionStatus {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::Pending),
            1 => Ok(Self::Rejected),
            2 => Ok(Self::PartiallyAccepted),
            3 => Ok(Self::Accepted),
            4 => Ok(Self::Locked),
            value => Err(laravel::Error::msg(format!("Invalid SubmissionStatus: {value}"))),
        }
    }
}

impl TryFrom<i32> for SubmissionStatus {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Pending),
            1 => Ok(Self::Rejected),
            2 => Ok(Self::PartiallyAccepted),
            3 => Ok(Self::Accepted),
            4 => Ok(Self::Locked),
            _ => Err(value),
        }
    }
}

impl From<SubmissionStatus> for Value<'_> {
    fn from(value: SubmissionStatus) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&SubmissionStatus> for Value<'_> {
    fn from(value: &SubmissionStatus) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for SubmissionStatus {
    fn localize(&self) -> &str {
        match self {
            SubmissionStatus::Pending => "Pending",
            SubmissionStatus::Rejected => "Rejected",
            SubmissionStatus::PartiallyAccepted => "Partially Accepted",
            SubmissionStatus::Accepted => "Accepted",
            SubmissionStatus::Locked => "Locked",
        }
    }
}

impl Nullable for SubmissionStatus {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

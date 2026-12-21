pub mod content;
pub mod features;
pub mod list;
mod submissionstatus;
mod submissiontype;

pub use submissionstatus::SubmissionStatus;
pub use submissiontype::SubmissionType;

pub trait LocalizedEnum {
    fn localize(&self) -> &str;
}

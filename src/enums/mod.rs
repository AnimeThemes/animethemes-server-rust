pub mod content;
pub mod document;
pub mod features;
pub mod list;
mod submissionstatus;

pub use submissionstatus::SubmissionStatus;

pub trait LocalizedEnum {
    fn localize(&self) -> &str;
}

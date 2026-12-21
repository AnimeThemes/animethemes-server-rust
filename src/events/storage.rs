use laravel::event::Event;
use laravel::queue::Queueable;

#[derive(Event, Queueable)]
pub struct StoredFileOrphaned {
    pub disks: Vec<String>,
    pub path: String,
}

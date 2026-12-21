use laravel::event::Event;

pub mod discord;
pub mod storage;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

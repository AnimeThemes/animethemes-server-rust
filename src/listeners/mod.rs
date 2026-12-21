use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

pub mod discord;
pub mod hashids;
pub mod reorder_after_delete;
pub mod storage;
pub mod verified;

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}

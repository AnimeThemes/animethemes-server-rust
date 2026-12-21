mod create_user;
mod print_schema;
mod prune_watch_history;
mod sync_entry_favorites;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("entry:sync-favorites-count").daily_at("23:56");
    schedule.command("prune:watch-history").daily();
}

mod create_user;
mod dump;
mod print_schema;
mod prune_watch_history;
mod sync_entry_favorites;
mod sync_entry_tracks;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("entry:sync-favorites-count").daily_at("23:56");
    schedule.command("entry:sync-tracks-count").daily_at("23:58");
    schedule.command("prune:watch-history").daily();

    schedule.command("db:prune").hourly_at(30).without_overlapping();
    schedule.command("db:dump-admin").daily().without_overlapping();
    schedule.command("db:dump-auth").every_six_hours().without_overlapping();
    schedule.command("db:dump-content").daily().without_overlapping();
    schedule.command("db:dump-document").daily().without_overlapping();
    schedule.command("db:dump-list").every_six_hours().without_overlapping();
    schedule
        .command("db:dump-submission")
        .every_six_hours()
        .without_overlapping();
}

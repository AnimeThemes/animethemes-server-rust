mod dump;
mod playlist;
mod user;

use crate::config::services::Services;

fn admin_channel() -> Option<u64> {
    laravel::config().section::<Services>().discord_admin_channel_id
}

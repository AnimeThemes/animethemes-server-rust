mod anime;
mod anime_series;
mod anime_studio;
mod artist;
mod artist_member;
mod audio;
mod entry;
mod entry_video;
mod image;
mod resource;
mod series;
mod song;
mod song_staff;
mod studio;
mod synonym;
mod theme;
mod theme_group;
mod theme_staff;
mod video;
mod video_script;

use crate::config::services::Services;

fn content_channel() -> Option<u64> {
    laravel::config().section::<Services>().discord_db_updates_channel_id
}

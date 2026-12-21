use laravel::config::{self};

#[derive(Clone, Debug, config::Section)]
pub struct FeaturesConfig {
    #[env("ALLOW_AUDIO_STREAMS", default = false)]
    pub allow_audio_streams: bool,

    #[env("ALLOW_VIDEO_STREAMS", default = false)]
    pub allow_video_streams: bool,

    #[env("ALLOW_SCRIPT_DOWNLOADING", default = false)]
    pub allow_script_downloading: bool,

    #[env("ALLOW_DISCORD_NOTIFICATIONS", default = false)]
    pub allow_discord_notifications: bool,

    #[env("ALLOW_PLAYLIST_MANAGEMENT", default = false)]
    pub allow_playlist_management: bool,

    #[env("ALLOW_REGISTRATION", default = false)]
    pub allow_registration: bool,

    #[env("ALLOW_SUBMISSIONS", default = false)]
    pub allow_submissions: bool,
}

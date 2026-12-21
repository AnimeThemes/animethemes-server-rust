use laravel::config::{self};

#[derive(Clone, Debug, config::Section)]
pub struct MediaConfig {
    #[env("AUDIO_PATH")]
    pub audio_path: Option<String>,

    #[env("AUDIO_DOMAIN")]
    pub audio_domain: Option<String>,

    #[env("AUDIO_NGINX_REDIRECT", required)]
    pub audio_nginx_redirect: String,

    #[env("VIDEO_PATH")]
    pub video_path: Option<String>,

    #[env("VIDEO_DOMAIN")]
    pub video_domain: Option<String>,

    #[env("VIDEO_NGINX_REDIRECT", required)]
    pub video_nginx_redirect: String,

    #[env("SCRIPT_PATH")]
    pub script_path: Option<String>,

    #[env("SCRIPT_DOMAIN")]
    pub script_domain: Option<String>,

    #[env("DUMP_DISK", default = "dumps_local")]
    pub dump_disk: String,

    #[env("IMAGE_DISK", default = "images_local")]
    pub image_disk: String,

    #[env("IMAGE_SUBMISSION_DISK", default = "images_submission_local")]
    pub image_submission_disk: String,

    #[env("VIDEO_DISKS", separator = ",", default = vec!["videos_local".to_owned()])]
    pub video_disks: Vec<String>,

    #[env("AUDIO_DISKS", separator = ",", default = vec!["audios_local".to_owned()])]
    pub audio_disks: Vec<String>,

    #[env("SCRIPT_DISK", default = "scripts_local")]
    pub script_disk: String,
}

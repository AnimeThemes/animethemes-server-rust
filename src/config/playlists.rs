use laravel::config;

#[derive(Clone, Debug, config::Section)]
pub struct PlaylistsConfig {
    #[env("USER_MAX_PLAYLISTS", default = 1000)]
    pub user_max_playlists: u64,

    #[env("PLAYLIST_MAX_TRACKS", default = 1000)]
    pub playlist_max_tracks: u64,
}

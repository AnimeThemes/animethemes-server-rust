use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Services {
    #[env("DISCORD_ADMIN_CHANNEL_ID")]
    pub discord_admin_channel_id: Option<u64>,

    #[env("DISCORD_DB_UPDATES_CHANNEL_ID")]
    pub discord_db_updates_channel_id: Option<u64>,

    #[env("DISCORD_SUBMISSIONS_CHANNEL_ID")]
    pub discord_submissions_channel_id: Option<u64>,

    #[env("DISCORD_TOKEN")]
    pub discord_token: Option<String>,
}

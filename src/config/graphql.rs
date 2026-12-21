use laravel::config::{self};

#[derive(Clone, config::Section)]
pub struct GraphqlConfig {
    #[env("API_TOKEN", required)]
    pub api_token: String,

    #[env("RATE_LIMIT", default = 90)]
    pub rate_limit: u32,

    #[env("DATALOADER_DELAY_MS", default = 1)]
    pub dataloader_delay_ms: u64,

    #[env("DATALOADER_DELAY_MS_INTERNAL", default = 10)]
    pub dataloader_delay_ms_internal: u64,

    #[env("DATALOADER_MAX_BATCH_SIZE", default = 1000)]
    pub dataloader_max_batch_size: usize,
}

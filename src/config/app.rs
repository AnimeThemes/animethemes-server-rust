use laravel::config::{self};

#[derive(Clone, config::Section)]
pub struct AppConfig {
    #[env("APP_SERVICE", default = "server-rs")]
    pub docker_service: String,

    #[env("TRUSTED_PROXIES", separator = ",", default = vec!["*".to_owned()])]
    pub trusted_proxies: Vec<String>,
}

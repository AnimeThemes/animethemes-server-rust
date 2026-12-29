use laravel::config::{self};

#[derive(Clone, config::Section)]
pub struct AppConfig {
    #[env("APP_SERVICE", default = "server-rs")]
    pub docker_service: String,
}

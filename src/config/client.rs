use laravel::config;

#[derive(Clone, Debug, config::Section)]
pub struct ClientConfig {
    #[env("CLIENT_URL", required)]
    pub client_url: String,

    #[env("CLIENT_PROFILE_URL", required)]
    pub client_profile_url: String,

    #[env("CLIENT_RESET_PASSWORD_URL", required)]
    pub client_reset_password_url: String,
}

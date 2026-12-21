use laravel::config;

#[derive(Clone, Debug, config::Section)]
pub struct HashidsConfig {
    #[env("HASHIDS_SALT", required)]
    pub salt: String,
}

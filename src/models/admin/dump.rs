use laravel::model::model;
use laravel::time::Timestamp;

#[model(table = "dumps")]
pub struct Dump {
    #[key]
    #[column("dump_id")]
    pub id: u64,
    pub path: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,
}

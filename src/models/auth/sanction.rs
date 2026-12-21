use std::fmt;
use std::str::FromStr;

use laravel::model::{BelongsToMany, model};
use laravel::time::Timestamp;

use crate::models::auth::{User, UserSanctionPivot};

#[model(table = "sanctions")]
pub struct Sanction {
    #[key]
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub created_at: Timestamp,
    #[serde(default)]
    pub updated_at: Timestamp,

    #[belongs_to_many(foreign_join_key = "sanction_id", related_join_key = "user_id")]
    pub users: BelongsToMany<User, UserSanctionPivot>,
}

#[derive(PartialEq, Eq)]
pub enum Sanctions {
    PlaylistManagement,
    FavoriteManagement,
}

impl Sanctions {
    pub fn get_forbidden_message(&self, message: String) -> String {
        match self {
            Sanctions::PlaylistManagement => {
                format!("You are not allowed to manage playlists {}.", message)
            }
            Sanctions::FavoriteManagement => {
                format!("You are not allowed to manage favorites {}.", message)
            }
        }
    }
}

impl FromStr for Sanctions {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "playlist management" => Ok(Sanctions::PlaylistManagement),
            "favorite management" => Ok(Sanctions::FavoriteManagement),
            _ => Err(()),
        }
    }
}

impl fmt::Display for Sanctions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Sanctions::PlaylistManagement => "playlist management",
            Sanctions::FavoriteManagement => "favorite management",
        };

        f.write_str(value)
    }
}

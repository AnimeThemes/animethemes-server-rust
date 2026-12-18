use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

use crate::models::auth::{Role, Roles, Sanction, UserRolePivot, UserSanctionPivot};
use crate::models::list::Playlist;
use crate::policies::has_any_role;

#[model(table = "users")]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    #[key]
    pub id: u64,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub email_verified_at: Option<Timestamp>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[serde(skip)]
    #[belongs_to_many(foreign_join_key = "user_id", related_join_key = "role_id")]
    pub roles: BelongsToMany<Role, UserRolePivot>,

    #[serde(skip)]
    #[belongs_to_many(foreign_join_key = "user_id", related_join_key = "sanction_id")]
    pub sanctions: BelongsToMany<Sanction, UserSanctionPivot>,

    #[serde(skip)]
    #[has_many(foreign_key = "user_id")]
    pub playlists: HasMany<Playlist>,
}

impl User {
    pub fn avatar_url(&self) -> String {
        let email = self.email.trim().to_lowercase();
        let hash = Sha256::digest(email.as_bytes());

        format!("https://gravatar.com/avatar/{}?s=256&d=identicon", hex::encode(hash))
    }

    pub fn is_moderator(&self) -> bool {
        has_any_role(&self.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator])
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }
}

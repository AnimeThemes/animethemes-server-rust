use std::fmt::{self};
use std::str::FromStr;

use laravel::db::Builder;
use laravel::db::schema::Blueprint;
use laravel::model::{BelongsToMany, Column, ManyToMany, create, model};
use laravel::time::Timestamp;
use spatie_permission::{GrantModel, Identifier, Permission, RoleModel};

use crate::models::auth::{User, UserRolePivot};

#[model(table = "roles")]
pub struct Role {
    #[key]
    pub id: i64,

    pub name: String,
    pub priority: i32,
    pub color: Option<String>,
    pub default: bool,
    pub guard_name: String,

    #[serde(default)]
    #[default]
    pub created_at: Timestamp,

    #[serde(default)]
    #[default]
    pub updated_at: Timestamp,

    #[serde(skip)]
    #[belongs_to_many(foreign_join_key = "role_id", related_join_key = "user_id")]
    pub users: BelongsToMany<User, UserRolePivot>,

    #[serde(skip)]
    #[belongs_to_many(
        table = "role_has_permissions",
        foreign_join_key = "role_id",
        related_join_key = "permission_id"
    )]
    pub permissions: BelongsToMany<Permission>,
}

impl GrantModel for Role {
    const NAME: Column<Self, String> = Self::name;
    const GUARD: Column<Self, String> = Self::guard_name;

    fn query() -> Builder<Self> {
        Self::query()
    }

    fn additional_columns(table: &mut Blueprint) {
        table.integer("priority").default(0);
        table.string("color").nullable();
        table.boolean("default").default(false);
        table.timestamps();
    }
}

impl RoleModel for Role {
    type Permission = Permission;
    type ModelKey = i64;
    type TeamKey = i64;

    const MODEL_ROLES: &'static str = "user_roles";
    const MODEL_MORPH_KEY: &'static str = "user_id";

    async fn create_role(name: &str, guard: &str, _team: Option<&str>) -> laravel::Result<Self> {
        create!(Role {
            name,
            guard_name: guard,
            priority: 0,
            default: false,
        })
        .await
    }

    fn permission_relation(&self) -> ManyToMany<Self, Permission> {
        self.permissions()
    }
}

#[derive(PartialEq, Eq)]
pub enum Roles {
    Admin,
    Encoder,
    Developer,
    ContentModerator,
    Patron,
    Contributor,
    Verified,
}

impl FromStr for Roles {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "Admin" => Ok(Roles::Admin),
            "Encoder" => Ok(Roles::Encoder),
            "Developer" => Ok(Roles::Developer),
            "Content Moderator" => Ok(Roles::ContentModerator),
            "Patron" => Ok(Roles::Patron),
            "Contributor" => Ok(Roles::Contributor),
            "Verified" => Ok(Roles::Verified),
            _ => Err(()),
        }
    }
}

impl AsRef<str> for Roles {
    fn as_ref(&self) -> &str {
        match self {
            Roles::Admin => "Admin",
            Roles::Encoder => "Encoder",
            Roles::Developer => "Developer",
            Roles::ContentModerator => "Content Moderator",
            Roles::Patron => "Patron",
            Roles::Contributor => "Contributor",
            Roles::Verified => "Verified",
        }
    }
}

impl From<Roles> for Identifier {
    fn from(role: Roles) -> Self {
        Self::from(role.as_ref())
    }
}

impl fmt::Display for Roles {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_ref())
    }
}

use laravel::model::{BelongsTo, Hooks, join_row, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::Artist;
use crate::models::content::submissions::forget_targets;

#[model(table = "artist_member", hooks)]
pub struct ArtistMember {
    #[key]
    pub id: u64,
    pub artist_id: u64,
    pub member_id: u64,
    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub notes: Option<String>,
    pub relevance: i32,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "artist_id")]
    pub artist: BelongsTo<Artist>,

    #[belongs_to(foreign_key = "member_id")]
    pub member: BelongsTo<Artist>,
}

#[join_row(table = "artist_member")]
pub struct ArtistMemberPivot {
    pub artist_id: u64,
    pub member_id: u64,
    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub notes: Option<String>,
    pub relevance: i32,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,
}

impl Nameable for ArtistMember {
    fn label(&self) -> &'static str {
        "Member"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        self.load_missing(ArtistMember::member).await?;

        self.member.get_name().await
    }
}

impl Hooks for ArtistMember {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<ArtistMember>([self.id]).await?;

        Ok(())
    }
}

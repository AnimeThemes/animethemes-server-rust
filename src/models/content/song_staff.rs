use laravel::db::Builder;
use laravel::model::{BelongsTo, Column, Draft, Hooks, model};
use laravel::time::Timestamp;
use laravel_sortable::Sortable;

use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Artist, Song};

#[model(table = "song_staff", hooks)]
pub struct SongStaff {
    #[key]
    pub id: u64,
    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub member_alias: Option<String>,
    pub member_as: Option<String>,
    pub relevance: i64,
    pub role: String,
    pub artist_id: u64,
    pub member_id: Option<u64>,
    pub song_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "artist_id")]
    pub artist: BelongsTo<Artist>,

    #[belongs_to(foreign_key = "member_id")]
    pub member: BelongsTo<Option<Artist>>,

    #[belongs_to(foreign_key = "song_id")]
    pub song: BelongsTo<Song>,
}

impl Sortable for SongStaff {
    fn order_column() -> Column<Self, i64> {
        Self::relevance
    }

    fn build_sort_query(model: &laravel_sortable::SortSubject<'_, Self>) -> Builder<Self> {
        let song_id = model.get(Self::song_id).copied().unwrap_or_default();

        Self::query().filter(Self::song_id.eq(song_id))
    }
}

impl Nameable for SongStaff {
    fn label(&self) -> &'static str {
        if self.member_id.is_some() { "Member" } else { "Artist" }
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        self.load_missing((SongStaff::artist, SongStaff::member)).await?;

        let artist = credited(
            self.artist.get_name().await?,
            self.alias.as_deref(),
            self.r#as.as_deref(),
        );

        let Some(member) = self.member.as_mut() else {
            return Ok(artist);
        };

        let member = credited(
            member.get_name().await?,
            self.member_alias.as_deref(),
            self.member_as.as_deref(),
        );

        Ok(format!("{member}**' of '**{artist}"))
    }
}

fn credited(name: String, alias: Option<&str>, r#as: Option<&str>) -> String {
    let name = alias.filter(|value| !value.is_empty()).map_or(name, str::to_owned);

    match r#as.filter(|value| !value.is_empty()) {
        Some(character) => format!("{character} (CV: {name})"),
        None => name,
    }
}

impl Hooks for SongStaff {
    async fn creating(draft: &mut Draft<Self>) -> laravel::Result<()> {
        laravel_sortable::creating(draft).await
    }

    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<SongStaff>([self.id]).await?;

        Ok(())
    }
}

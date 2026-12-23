use laravel::model::{BelongsTo, Hooks, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Artist, Theme};

#[model(table = "theme_staff", hooks)]
pub struct ThemeStaff {
    #[key]
    pub id: u64,
    pub alias: Option<String>,
    pub relevance: i32,
    pub role: String,
    pub artist_id: u64,
    pub theme_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "artist_id")]
    pub artist: BelongsTo<Artist>,

    #[belongs_to(foreign_key = "theme_id")]
    pub theme: BelongsTo<Theme>,
}

impl Nameable for ThemeStaff {
    fn label(&self) -> &'static str {
        "Artist"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        self.load_missing(ThemeStaff::artist).await?;

        match self.alias.clone() {
            Some(alias) => Ok(alias),
            None => self.artist.get_name().await,
        }
    }
}

impl Hooks for ThemeStaff {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<ThemeStaff>([self.id]).await?;

        Ok(())
    }
}

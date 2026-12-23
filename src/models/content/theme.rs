use laravel::model::{BelongsTo, HasMany, Hooks, MorphRelation, model};
use laravel::time::Timestamp;

use crate::enums::LocalizedEnum;
use crate::enums::content::ThemeType;
use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, Entry, Resource, Song, SubmissionChange, ThemeGroup, ThemeStaff};
use crate::search::documents::ThemeDocument;

#[model(table = "themes", hooks, searchable(document = ThemeDocument))]
pub struct Theme {
    #[key]
    #[column("theme_id")]
    pub id: u64,
    pub anime_id: u64,
    pub group_id: Option<u64>,
    pub sequence: Option<i32>,
    pub slug: String,
    pub song_id: Option<u64>,
    pub r#type: ThemeType,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "anime_id")]
    pub anime: BelongsTo<Anime>,

    #[belongs_to(foreign_key = "song_id")]
    pub song: BelongsTo<Option<Song>>,

    #[belongs_to(foreign_key = "group_id")]
    pub theme_group: BelongsTo<Option<ThemeGroup>>,

    #[has_many(foreign_key = "theme_id")]
    pub entries: HasMany<Entry>,
}

#[model(table = "draft_themes")]
pub struct DraftTheme {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub sequence: Option<i32>,
    pub slug: Option<String>,
    pub r#type: Option<ThemeType>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "theme_submission_id")]
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Theme {
    fn label(&self) -> &'static str {
        "Theme"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        self.load_missing((Theme::anime, Theme::song, Theme::theme_group))
            .await?;

        let mut name = format!("{} {}", self.anime.get_name().await?, self.r#type.localize());

        if self.r#type == ThemeType::IN {
            if let Some(song) = self.song.as_mut() {
                name.push_str(&format!(" \"{}\" ", song.get_name().await?));
            }
        } else {
            name.push_str(&self.sequence.unwrap_or(1).to_string());
        }

        if let Some(group) = self.theme_group.as_ref() {
            name.push_str(&format!("-{}", group.slug));
        }

        Ok(name.trim().to_owned())
    }
}

impl Hooks for Theme {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Theme>([self.id]).await?;

        forget_targets::<Entry>(
            Entry::query()
                .filter(Entry::theme_id.eq(self.id))
                .select_column(Entry::id),
        )
        .await?;

        forget_targets::<ThemeStaff>(
            ThemeStaff::query()
                .filter(ThemeStaff::theme_id.eq(self.id))
                .select_column(ThemeStaff::id),
        )
        .await?;

        for model in Resource::query()
            .has_where(Resource::resourceable.of::<Entry>(), Entry::theme_id.eq(self.id))
            .get()
            .await?
        {
            model.delete().await?;
        }

        Ok(())
    }
}

use futures_util::TryStreamExt;
use laravel::model::{BelongsTo, BelongsToMany, HasMany, Hooks, MorphMany, MorphRelation, Relation, model};
use laravel::time::Timestamp;

use crate::enums::LocalizedEnum;
use crate::enums::content::ThemeType;
use crate::models::Nameable;
use crate::models::content::entry_videos::EntryVideoPivot;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Resource, SubmissionChange, Theme, Video};
use crate::models::user::Favorite;
use crate::search::documents::EntryDocument;

#[model(table = "entries", hooks, searchable(document = EntryDocument))]
pub struct Entry {
    #[key]
    #[column("entry_id")]
    pub id: u64,
    pub theme_id: u64,
    pub episodes: Option<String>,
    #[default]
    pub favorites_count: i32,
    pub notes: Option<String>,
    #[default]
    pub nsfw: bool,
    #[default]
    pub spoiler: bool,
    #[default]
    pub tracks_count: i32,
    pub version: i32,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "theme_id")]
    pub theme: BelongsTo<Theme>,

    #[morph_many(Resource::resourceable)]
    pub resources: MorphMany<Resource>,

    #[belongs_to_many(foreign_join_key = "entry_id", related_join_key = "video_id")]
    pub videos: BelongsToMany<Video, EntryVideoPivot>,
}

#[model(table = "draft_entries")]
pub struct DraftEntry {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub episodes: Option<String>,
    pub notes: Option<String>,
    pub nsfw: Option<bool>,
    pub spoiler: Option<bool>,
    pub version: Option<i32>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "entry_submission_id")]
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Entry {
    fn label(&self) -> &'static str {
        "Entry"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        self.load_missing(Entry::theme.with((Theme::anime, Theme::theme_group)))
            .await?;

        let version = self.version;
        let theme = &mut *self.theme;
        let mut name = format!("{} {}", theme.anime.get_name().await?, theme.r#type.localize());

        if theme.r#type != ThemeType::IN {
            name.push_str(&theme.sequence.unwrap_or(1).to_string());
        }

        if version != 1 {
            name.push_str(&format!("v{version}"));
        }

        if let Some(group) = theme.theme_group.as_ref() {
            name.push_str(&format!("-{}", group.slug));
        }

        Ok(name)
    }
}

impl Hooks for Entry {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Entry>([self.id]).await?;
        for model in Resource::query().filter(Resource::resourceable.is(self)).get().await? {
            model.delete().await?;
        }

        let mut favorites = Favorite::query()
            .filter(Favorite::favoriteable.is(self))
            .lazy_by_id(100);

        while let Some(favorite) = favorites.try_next().await? {
            favorite.delete().await?;
        }

        Ok(())
    }
}

use async_graphql::{ComplexObject, Context, SimpleObject};

use crate::Result;
use crate::enums::LocalizedEnum;
use crate::enums::content::ThemeType;
use crate::graphql::loaders::content::global::anime::AnimeLoader;
use crate::graphql::loaders::content::global::song::SongLoader;
use crate::graphql::loaders::content::global::themegroup::ThemeGroupLoader;
use crate::graphql::loaders::content::theme::theme_entries::ThemeEntriesLoader;
use crate::graphql::loaders::content::theme::theme_staffs::ThemeStaffsLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::anime::Anime;
use crate::graphql::types::content::entry::Entry;
use crate::graphql::types::content::song::Song;
use crate::graphql::types::content::theme_staff::ThemeStaff;
use crate::graphql::types::content::themegroup::ThemeGroup;
use crate::models::content::{DraftTheme as DraftThemeModel, Theme as ThemeModel};

/// Represents an OP or ED sequence for an anime.
///
/// For example, the anime Bakemonogatari has five OP themes and one ED theme.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Theme {
    /// The primary key of the resource
    pub id: u64,
    #[graphql(skip)]
    pub anime_id: u64,
    #[graphql(skip)]
    pub group_id: Option<u64>,
    /// The numeric ordering of the theme
    pub sequence: Option<i32>,
    #[graphql(skip)]
    pub song_id: Option<u64>,
    /// The slug that represents the theme.
    pub slug: String,
    /// The type of the sequence
    pub r#type: ThemeType,
    /// The localized string value of the type field
    pub type_localized: String,
}

#[ComplexObject]
impl Theme {
    async fn anime(&self, ctx: &Context<'_>) -> Result<Anime> {
        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeLoader>>();

        let anime = loader.load_one(self.anime_id).await?.ok_or("Anime not found")?;

        Ok(anime.into())
    }

    async fn entries(&self, ctx: &Context<'_>) -> Result<Vec<Entry>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeEntriesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(Entry::from).collect())
    }

    async fn song(&self, ctx: &Context<'_>) -> Result<Option<Song>> {
        let Some(song_id) = self.song_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SongLoader>>();

        Ok(loader.load_one(song_id).await?.map(Into::into))
    }

    async fn group(&self, ctx: &Context<'_>) -> Result<Option<ThemeGroup>> {
        let Some(group_id) = self.group_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeGroupLoader>>();

        Ok(loader.load_one(group_id).await?.map(Into::into))
    }

    async fn staff(&self, ctx: &Context<'_>) -> Result<Vec<ThemeStaff>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeStaffsLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(ThemeStaff::from).collect())
    }
}

impl From<ThemeModel> for Theme {
    fn from(model: ThemeModel) -> Self {
        Self {
            id: model.id,
            anime_id: model.anime_id,
            group_id: model.group_id,
            sequence: model.sequence,
            song_id: model.song_id,
            slug: model.slug,
            r#type: model.r#type,
            type_localized: model.r#type.localize().to_string(),
        }
    }
}

#[derive(SimpleObject)]
pub struct DraftTheme {
    pub id: u64,
    pub sequence: Option<i32>,
    pub slug: Option<String>,
    pub r#type: Option<ThemeType>,
}

impl From<DraftThemeModel> for DraftTheme {
    fn from(model: DraftThemeModel) -> Self {
        Self {
            id: model.id,
            sequence: model.sequence,
            slug: model.slug,
            r#type: model.r#type,
        }
    }
}

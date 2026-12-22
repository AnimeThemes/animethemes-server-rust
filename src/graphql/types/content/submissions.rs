use async_graphql::{ComplexObject, Context, Object, Result, SimpleObject};
use laravel::auth::{Auth, Authorizable};
use laravel::time::Timestamp;

use crate::enums::{SubmissionStatus, SubmissionType};
use crate::graphql::loaders::content::global::anime::{AnimeLoader, DraftAnimeLoader};
use crate::graphql::loaders::content::global::animeseries::AnimeSeriesModelLoader;
use crate::graphql::loaders::content::global::animestudio::AnimeStudioModelLoader;
use crate::graphql::loaders::content::global::artist::{ArtistLoader, ArtistMemberModelLoader, DraftArtistLoader};
use crate::graphql::loaders::content::global::entry::{DraftEntryLoader, EntryLoader};
use crate::graphql::loaders::content::global::image::{DraftImageLoader, ImageLoader};
use crate::graphql::loaders::content::global::resource::{DraftResourceLoader, ResourceLoader};
use crate::graphql::loaders::content::global::series::{DraftSeriesLoader, SeriesLoader};
use crate::graphql::loaders::content::global::song::{DraftSongLoader, SongLoader};
use crate::graphql::loaders::content::global::songstaff::SongStaffLoader;
use crate::graphql::loaders::content::global::studio::{DraftStudioLoader, StudioLoader};
use crate::graphql::loaders::content::global::synonym::{DraftSynonymLoader, SynonymLoader};
use crate::graphql::loaders::content::global::theme::{DraftThemeLoader, ThemeLoader, ThemeStaffModelLoader};
use crate::graphql::loaders::content::global::themegroup::{DraftThemeGroupLoader, ThemeGroupLoader};
use crate::graphql::loaders::content::global::user::UserLoader;
use crate::graphql::loaders::content::submissions::{
    SubmissionComparisonLoader, SubmissionComparisonLoaderKey, SubmissionEdgeLoader,
};
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::auth::user::User;
use crate::graphql::types::content::anime::{Anime, DraftAnime};
use crate::graphql::types::content::anime_series::AnimeSeries;
use crate::graphql::types::content::anime_studios::AnimeStudio;
use crate::graphql::types::content::artist::{Artist, DraftArtist};
use crate::graphql::types::content::artist_member::ArtistMember;
use crate::graphql::types::content::entry::{DraftEntry, Entry};
use crate::graphql::types::content::image::{DraftImage, Image};
use crate::graphql::types::content::resource::{DraftExternalResource, ExternalResource};
use crate::graphql::types::content::series::{DraftSeries, Series};
use crate::graphql::types::content::song::Song;
use crate::graphql::types::content::song_staff::SongStaff;
use crate::graphql::types::content::studio::{DraftStudio, Studio};
use crate::graphql::types::content::synonym::{DraftSynonym, Synonym};
use crate::graphql::types::content::theme::{DraftTheme, Theme};
use crate::graphql::types::content::theme_staff::ThemeStaff;
use crate::graphql::types::content::themegroup::{DraftThemeGroup, ThemeGroup};
use crate::graphql::utils::{format_datetime, format_option_datetime};
use crate::models::auth::User as UserModel;
use crate::models::content::{
    Submission as SubmissionModel, SubmissionComparison as SubmissionComparisonModel, SubmissionComparisonType,
    SubmissionEdge as SubmissionEdgeModel,
};
use crate::policies::user::submission::SubmissionPolicy;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Submission {
    pub id: u64,

    #[graphql(skip)]
    pub submitter_id: Option<u64>,

    #[graphql(skip)]
    pub moderator_id: Option<u64>,

    #[graphql(skip)]
    pub anime_id: Option<u64>,

    #[graphql(skip)]
    pub anime_submission_id: Option<u64>,

    #[graphql(skip)]
    pub artist_id: Option<u64>,

    #[graphql(skip)]
    pub artist_submission_id: Option<u64>,

    /// What the submission targets
    pub r#type: SubmissionType,

    /// The sources to support the submission
    pub sources: String,
    /// The notes from who handled the submission
    pub moderator_notes: Option<String>,
    /// The current status of the submission
    pub status: SubmissionStatus,
    /// The general fields the submitter changed or cleared
    pub changed_fields: Vec<String>,

    #[graphql(skip)]
    pub created_at: Timestamp,

    #[graphql(skip)]
    pub finished_at: Option<Timestamp>,
}

#[ComplexObject]
impl Submission {
    /// The date that the resource was created
    async fn created_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    /// The date that the submission was fully handled
    async fn finished_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<Option<String>> {
        format_option_datetime(self.finished_at.as_ref(), &format)
    }

    /// Who made the submission
    async fn submitter(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let Some(user_id) = self.submitter_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<UserLoader>>();

        Ok(loader.load_one(user_id).await?.map(Into::into))
    }

    /// Who handled the submission
    async fn moderator(&self, ctx: &Context<'_>) -> Result<Option<User>> {
        let Some(moderator_id) = self.moderator_id else {
            return Ok(None);
        };

        let Some(user) = ctx.data::<Auth<UserModel>>()?.user().await? else {
            return Ok(None);
        };

        if !user.can(SubmissionPolicy::view_any, ()).await? {
            return Ok(None);
        }

        let loader = ctx.data_unchecked::<SharedDataLoader<UserLoader>>();

        Ok(loader.load_one(moderator_id).await?.map(Into::into))
    }

    /// The anime who is pending a submission
    async fn anime(&self, ctx: &Context<'_>) -> Result<Option<Anime>> {
        let Some(anime_id) = self.anime_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeLoader>>();

        Ok(loader.load_one(anime_id).await?.map(Into::into))
    }

    /// The requested changes to the anime
    async fn anime_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftAnime>> {
        let Some(anime_submission_id) = self.anime_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftAnimeLoader>>();

        Ok(loader.load_one(anime_submission_id).await?.map(Into::into))
    }

    /// The artist who is pending a submission
    async fn artist(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(artist_id) = self.artist_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(artist_id).await?.map(Into::into))
    }

    /// The requested changes to the artist
    async fn artist_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftArtist>> {
        let Some(artist_submission_id) = self.artist_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftArtistLoader>>();

        Ok(loader.load_one(artist_submission_id).await?.map(Into::into))
    }

    async fn synonyms(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::Synonym,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn resources(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::Resource,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn themes(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::Theme,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn entries(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::Entry,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn song_staffs(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::SongStaff,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn series(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::AnimeSeries,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn artist_members(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::ArtistMember,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn theme_staffs(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::ThemeStaff,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn images(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::Image,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }

    async fn studios(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionComparison>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionComparisonLoader>>();

        let models = loader
            .load_one(SubmissionComparisonLoaderKey {
                key: self.id,
                r#type: SubmissionComparisonType::AnimeStudio,
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionComparison::from).collect())
    }
}

/// Snapshot of the database
pub struct SubmissionComparison {
    pub id: u64,
    anime_series_id: Option<u64>,
    anime_studio_id: Option<u64>,
    theme_id: Option<u64>,
    entry_id: Option<u64>,
    resource_id: Option<u64>,
    synonym_id: Option<u64>,
    song_staff_id: Option<u64>,
    image_id: Option<u64>,
    artist_member_id: Option<u64>,
    theme_staff_id: Option<u64>,
}

#[Object]
impl SubmissionComparison {
    async fn id(&self) -> u64 {
        self.id
    }

    /// The requested changes to the snapshot
    async fn submission(&self, ctx: &Context<'_>) -> Result<SubmissionEdge> {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionEdgeLoader>>();

        let model = loader.load_one(self.id).await?.ok_or("Submission edge not found")?;

        Ok(model.into())
    }

    /// The anime series pivot pending an update
    async fn anime_series(&self, ctx: &Context<'_>) -> Result<Option<AnimeSeries>> {
        let Some(anime_series_id) = self.anime_series_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeSeriesModelLoader>>();

        Ok(loader.load_one(anime_series_id).await?.map(Into::into))
    }

    /// The anime studio pivot pending an update
    async fn anime_studio(&self, ctx: &Context<'_>) -> Result<Option<AnimeStudio>> {
        let Some(anime_studio_id) = self.anime_studio_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeStudioModelLoader>>();

        Ok(loader.load_one(anime_studio_id).await?.map(Into::into))
    }

    /// The theme pending an update
    async fn theme(&self, ctx: &Context<'_>) -> Result<Option<Theme>> {
        let Some(theme_id) = self.theme_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeLoader>>();

        Ok(loader.load_one(theme_id).await?.map(Into::into))
    }

    /// The entry pending an update
    async fn entry(&self, ctx: &Context<'_>) -> Result<Option<Entry>> {
        let Some(entry_id) = self.entry_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<EntryLoader>>();

        Ok(loader.load_one(entry_id).await?.map(Into::into))
    }

    /// The resource pending an update
    async fn resource(&self, ctx: &Context<'_>) -> Result<Option<ExternalResource>> {
        let Some(resource_id) = self.resource_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ResourceLoader>>();

        Ok(loader.load_one(resource_id).await?.map(Into::into))
    }

    /// The synonym pending an update
    async fn synonym(&self, ctx: &Context<'_>) -> Result<Option<Synonym>> {
        let Some(synonym_id) = self.synonym_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SynonymLoader>>();

        Ok(loader.load_one(synonym_id).await?.map(Into::into))
    }

    /// The artist member pending an update
    async fn artist_member(&self, ctx: &Context<'_>) -> Result<Option<ArtistMember>> {
        let Some(id) = self.artist_member_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistMemberModelLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The theme staff pending an update
    async fn theme_staff(&self, ctx: &Context<'_>) -> Result<Option<ThemeStaff>> {
        let Some(id) = self.theme_staff_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeStaffModelLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The image pending an update
    async fn image(&self, ctx: &Context<'_>) -> Result<Option<Image>> {
        let Some(image_id) = self.image_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ImageLoader>>();

        Ok(loader.load_one(image_id).await?.map(Into::into))
    }

    /// The song staff pending an update
    async fn song_staff(&self, ctx: &Context<'_>) -> Result<Option<SongStaff>> {
        let Some(song_staff_id) = self.song_staff_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SongStaffLoader>>();

        Ok(loader.load_one(song_staff_id).await?.map(Into::into))
    }
}

/// The proposed fields to update or a new draft
#[derive(SimpleObject, Default)]
#[graphql(complex)]
pub struct SubmissionEdge {
    pub id: u64,
    #[graphql(skip)]
    theme_submission_id: Option<u64>,
    #[graphql(skip)]
    entry_submission_id: Option<u64>,
    #[graphql(skip)]
    resource_submission_id: Option<u64>,
    #[graphql(skip)]
    synonym_submission_id: Option<u64>,
    #[graphql(skip)]
    image_submission_id: Option<u64>,
    #[graphql(skip)]
    song_id: Option<u64>,
    #[graphql(skip)]
    song_submission_id: Option<u64>,
    #[graphql(skip)]
    group_id: Option<u64>,
    #[graphql(skip)]
    group_submission_id: Option<u64>,
    #[graphql(skip)]
    artist_id: Option<u64>,
    #[graphql(skip)]
    artist_submission_id: Option<u64>,
    #[graphql(skip)]
    member_id: Option<u64>,
    #[graphql(skip)]
    member_submission_id: Option<u64>,
    #[graphql(skip)]
    series_id: Option<u64>,
    #[graphql(skip)]
    series_submission_id: Option<u64>,
    #[graphql(skip)]
    studio_id: Option<u64>,
    #[graphql(skip)]
    studio_submission_id: Option<u64>,

    /// Updated pivot field for song-staff or artist-member
    pub alias: Option<String>,
    /// Updated pivot field for song-staff or artist-member
    pub r#as: Option<String>,
    /// Updated pivot field for song-staff
    pub member_alias: Option<String>,
    /// Updated pivot field for song-staff
    pub member_as: Option<String>,
    /// Updated pivot field for artist-member
    pub notes: Option<String>,
    /// Updated pivot field for song-staff
    pub role: Option<String>,
    /// Updated pivot field for song-staff or artist-member
    pub relevance: Option<i64>,
}

#[ComplexObject]
impl SubmissionEdge {
    /// The requested changes to the existing theme or a new theme
    async fn theme_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftTheme>> {
        let Some(theme_submission_id) = self.theme_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftThemeLoader>>();

        Ok(loader.load_one(theme_submission_id).await?.map(Into::into))
    }

    /// The requested changes to the existing entry or a new entry
    async fn entry_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftEntry>> {
        let Some(entry_submission_id) = self.entry_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftEntryLoader>>();

        Ok(loader.load_one(entry_submission_id).await?.map(Into::into))
    }

    /// The requested changes to the existing resource or a new resource
    async fn resource_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftExternalResource>> {
        let Some(id) = self.resource_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftResourceLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing synonym or a new synonym
    async fn synonym_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftSynonym>> {
        let Some(id) = self.synonym_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftSynonymLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    async fn image_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftImage>> {
        let Some(id) = self.image_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftImageLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing song to be associated with the theme
    async fn song(&self, ctx: &Context<'_>) -> Result<Option<Song>> {
        let Some(id) = self.song_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SongLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing song or a new song
    async fn song_submission(&self, ctx: &Context<'_>) -> Result<Option<Song>> {
        let Some(id) = self.song_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftSongLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing group to be associated with the theme
    async fn group(&self, ctx: &Context<'_>) -> Result<Option<ThemeGroup>> {
        let Some(id) = self.group_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeGroupLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing group or a new group
    async fn group_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftThemeGroup>> {
        let Some(id) = self.group_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftThemeGroupLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing artist to be associated with the song staff
    async fn artist(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(id) = self.artist_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing artist or a new artist to the song staff
    async fn artist_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftArtist>> {
        let Some(id) = self.artist_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing member to be associated with the song staff
    async fn member(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(id) = self.member_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing member or a new member to the song staff
    async fn member_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftArtist>> {
        let Some(id) = self.member_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing series to be associated with the anime
    async fn series(&self, ctx: &Context<'_>) -> Result<Option<Series>> {
        let Some(id) = self.series_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SeriesLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The new series to be associated with the anime
    async fn series_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftSeries>> {
        let Some(id) = self.series_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftSeriesLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing studio to be associated with the anime
    async fn studio(&self, ctx: &Context<'_>) -> Result<Option<Studio>> {
        let Some(id) = self.studio_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<StudioLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The new studio to be associated with the anime
    async fn studio_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftStudio>> {
        let Some(id) = self.studio_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftStudioLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }
}

impl From<SubmissionModel> for Submission {
    fn from(model: SubmissionModel) -> Self {
        Self {
            r#type: model.r#type,
            changed_fields: model.changed_fields.clone().map(|fields| fields.0).unwrap_or_default(),
            artist_id: model.artist_id,
            artist_submission_id: model.artist_submission_id,
            id: model.id,
            sources: model.sources.clone(),
            moderator_notes: model.moderator_notes.clone(),
            status: model.status,
            submitter_id: model.user_id,
            moderator_id: model.moderator_id,
            anime_id: model.anime_id,
            anime_submission_id: model.anime_submission_id,
            created_at: model.created_at,
            finished_at: model.finished_at,
        }
    }
}

impl From<SubmissionComparisonModel> for SubmissionComparison {
    fn from(model: SubmissionComparisonModel) -> Self {
        Self {
            id: model.id,
            anime_series_id: model.anime_series_id,
            anime_studio_id: model.anime_studio_id,
            theme_id: model.theme_id,
            entry_id: model.entry_id,
            resource_id: model.resource_id,
            synonym_id: model.synonym_id,
            song_staff_id: model.song_staff_id,
            image_id: model.image_id,
            artist_member_id: model.artist_member_id,
            theme_staff_id: model.theme_staff_id,
        }
    }
}
impl From<SubmissionEdgeModel> for SubmissionEdge {
    fn from(model: SubmissionEdgeModel) -> Self {
        Self {
            id: model.id,
            theme_submission_id: model.theme_submission_id,
            entry_submission_id: model.entry_submission_id,
            resource_submission_id: model.resource_submission_id,
            synonym_submission_id: model.synonym_submission_id,
            image_submission_id: model.image_submission_id,
            song_id: model.song_id,
            song_submission_id: model.song_submission_id,
            group_id: model.group_id,
            group_submission_id: model.group_submission_id,
            artist_id: model.artist_id,
            artist_submission_id: model.artist_submission_id,
            member_id: model.member_id,
            member_submission_id: model.member_submission_id,
            series_id: model.series_id,
            series_submission_id: model.series_submission_id,
            studio_id: model.studio_id,
            studio_submission_id: model.studio_submission_id,
            alias: model.alias.clone(),
            r#as: model.r#as.clone(),
            member_alias: model.member_alias.clone(),
            member_as: model.member_as.clone(),
            notes: model.notes.clone(),
            role: model.role.clone(),
            relevance: model.relevance,
        }
    }
}

use async_graphql::{ComplexObject, Context, Object, SimpleObject};
use laravel::auth::{Auth, Authorizable};
use laravel::model::{Model, MorphType, Variant};
use laravel::time::Timestamp;

use crate::Result;
use crate::enums::{SubmissionChangeStatus, SubmissionStatus, SubmissionType};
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
use crate::graphql::loaders::content::submissions::{SubmissionChangeLoader, SubmissionChangeLoaderKey};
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
use crate::graphql::types::content::song::{DraftSong, Song};
use crate::graphql::types::content::song_staff::SongStaff;
use crate::graphql::types::content::studio::{DraftStudio, Studio};
use crate::graphql::types::content::synonym::{DraftSynonym, Synonym};
use crate::graphql::types::content::theme::{DraftTheme, Theme};
use crate::graphql::types::content::theme_staff::ThemeStaff;
use crate::graphql::types::content::themegroup::{DraftThemeGroup, ThemeGroup};
use crate::graphql::utils::{format_datetime, format_option_datetime};
use crate::models::auth::User as UserModel;
use crate::models::content::{
    Anime as AnimeModel, AnimeSeries as AnimeSeriesModel, AnimeStudio as AnimeStudioModel, Artist as ArtistModel,
    ArtistMember as ArtistMemberModel, ChangeTarget, DraftAnime as DraftAnimeModel, DraftArtist as DraftArtistModel,
    Entry as EntryModel, Image as ImageModel, Resource as ResourceModel, Series as SeriesModel, Song as SongModel,
    SongStaff as SongStaffModel, Studio as StudioModel, Submission as SubmissionModel,
    SubmissionChange as SubmissionChangeModel, Synonym as SynonymModel, Theme as ThemeModel,
    ThemeGroup as ThemeGroupModel, ThemeStaff as ThemeStaffModel,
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

    #[graphql(skip)]
    pub kind: Option<SubmissionType>,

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
    /// What the submission targets
    async fn r#type(&self) -> Result<SubmissionType> {
        Ok(self.kind.ok_or("The submission has no draft")?)
    }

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

    /// The artist who is pending a submission
    async fn artist(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(artist_id) = self.artist_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(artist_id).await?.map(Into::into))
    }

    async fn synonyms(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<SynonymModel>(ctx).await
    }

    async fn resources(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<ResourceModel>(ctx).await
    }

    async fn themes(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<ThemeModel>(ctx).await
    }

    async fn entries(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<EntryModel>(ctx).await
    }

    async fn song_staffs(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<SongStaffModel>(ctx).await
    }

    async fn anime_series(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<AnimeSeriesModel>(ctx).await
    }

    async fn artist_members(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<ArtistMemberModel>(ctx).await
    }

    async fn theme_staffs(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<ThemeStaffModel>(ctx).await
    }

    async fn images(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<ImageModel>(ctx).await
    }

    async fn anime_studios(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<AnimeStudioModel>(ctx).await
    }

    async fn songs(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<SongModel>(ctx).await
    }

    async fn artists(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        let changes = self.changes::<ArtistModel>(ctx).await?;

        Ok(changes
            .into_iter()
            .filter(|change| {
                self.artist_submission_id.is_none() || change.0.artist_submission_id != self.artist_submission_id
            })
            .collect())
    }

    /// The change to the anime or artist of the submission
    async fn root_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        let change = match (self.anime_submission_id, self.artist_submission_id) {
            (Some(draft), _) => self
                .changes::<AnimeModel>(ctx)
                .await?
                .into_iter()
                .find(|change| change.0.anime_submission_id == Some(draft)),
            (_, Some(draft)) => self
                .changes::<ArtistModel>(ctx)
                .await?
                .into_iter()
                .find(|change| change.0.artist_submission_id == Some(draft)),
            _ => None,
        };

        Ok(change)
    }

    async fn groups(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<ThemeGroupModel>(ctx).await
    }

    async fn series(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<SeriesModel>(ctx).await
    }

    async fn studios(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>> {
        self.changes::<StudioModel>(ctx).await
    }
}

impl Submission {
    async fn changes<M: Model>(&self, ctx: &Context<'_>) -> Result<Vec<SubmissionChange>>
    where
        ChangeTarget: Variant<M>,
    {
        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionChangeLoader>>();

        let models = loader
            .load_one(SubmissionChangeLoaderKey {
                key: self.id,
                target_type: MorphType::of::<M>(),
            })
            .await?
            .unwrap_or_default();

        Ok(models.into_iter().map(SubmissionChange::from).collect())
    }
}

pub struct SubmissionChange(SubmissionChangeModel);

impl SubmissionChange {
    async fn draft_change<M: Model>(
        &self,
        ctx: &Context<'_>,
        draft: Option<u64>,
        of: impl Fn(&SubmissionChangeModel) -> Option<u64>,
    ) -> Result<Option<SubmissionChange>>
    where
        ChangeTarget: Variant<M>,
    {
        let Some(draft) = draft.filter(|_| !self.0.target_type.is::<M>()) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SubmissionChangeLoader>>();

        let changes = loader
            .load_one(SubmissionChangeLoaderKey {
                key: self.0.submission_id,
                target_type: MorphType::of::<M>(),
            })
            .await?
            .unwrap_or_default();

        Ok(changes
            .into_iter()
            .find(|change| of(change) == Some(draft))
            .map(SubmissionChange))
    }
}

/// A change requested by the submission
#[Object]
impl SubmissionChange {
    async fn id(&self) -> u64 {
        self.0.id
    }

    /// The review status of the change
    async fn status(&self) -> SubmissionChangeStatus {
        self.0.status
    }

    /// The change this one belongs to
    async fn parent_id(&self) -> Option<u64> {
        self.0.parent_id
    }

    /// The change of the requested song
    async fn song_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        self.draft_change::<SongModel>(ctx, self.0.song_submission_id, |change| change.song_submission_id)
            .await
    }

    /// The change of the requested group
    async fn group_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        self.draft_change::<ThemeGroupModel>(ctx, self.0.group_submission_id, |change| change.group_submission_id)
            .await
    }

    /// The change of the requested artist
    async fn artist_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        self.draft_change::<ArtistModel>(ctx, self.0.artist_submission_id, |change| change.artist_submission_id)
            .await
    }

    /// The change of the requested member
    async fn member_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        self.draft_change::<ArtistModel>(ctx, self.0.member_submission_id, |change| change.artist_submission_id)
            .await
    }

    /// The change of the requested series
    async fn series_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        self.draft_change::<SeriesModel>(ctx, self.0.series_submission_id, |change| change.series_submission_id)
            .await
    }

    /// The change of the requested studio
    async fn studio_change(&self, ctx: &Context<'_>) -> Result<Option<SubmissionChange>> {
        self.draft_change::<StudioModel>(ctx, self.0.studio_submission_id, |change| change.studio_submission_id)
            .await
    }

    /// The anime of the change
    async fn anime(&self, ctx: &Context<'_>) -> Result<Option<Anime>> {
        let Some(id) = self.0.target_of::<AnimeModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested anime
    async fn anime_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftAnime>> {
        let Some(id) = self.0.anime_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftAnimeLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The anime series pivot pending an update
    async fn anime_series(&self, ctx: &Context<'_>) -> Result<Option<AnimeSeries>> {
        let Some(id) = self.0.target_of::<AnimeSeriesModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeSeriesModelLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The anime studio pivot pending an update
    async fn anime_studio(&self, ctx: &Context<'_>) -> Result<Option<AnimeStudio>> {
        let Some(id) = self.0.target_of::<AnimeStudioModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AnimeStudioModelLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The theme pending an update
    async fn theme(&self, ctx: &Context<'_>) -> Result<Option<Theme>> {
        let Some(id) = self.0.target_of::<ThemeModel>().or(self.0.theme_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The entry pending an update
    async fn entry(&self, ctx: &Context<'_>) -> Result<Option<Entry>> {
        let Some(id) = self.0.target_of::<EntryModel>().or(self.0.entry_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<EntryLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The resource pending an update
    async fn resource(&self, ctx: &Context<'_>) -> Result<Option<ExternalResource>> {
        let Some(id) = self.0.target_of::<ResourceModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ResourceLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The synonym pending an update
    async fn synonym(&self, ctx: &Context<'_>) -> Result<Option<Synonym>> {
        let Some(id) = self.0.target_of::<SynonymModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SynonymLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The artist member pending an update
    async fn artist_member(&self, ctx: &Context<'_>) -> Result<Option<ArtistMember>> {
        let Some(id) = self.0.target_of::<ArtistMemberModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistMemberModelLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The theme staff pending an update
    async fn theme_staff(&self, ctx: &Context<'_>) -> Result<Option<ThemeStaff>> {
        let Some(id) = self.0.target_of::<ThemeStaffModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeStaffModelLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The image pending an update
    async fn image(&self, ctx: &Context<'_>) -> Result<Option<Image>> {
        let Some(id) = self.0.target_of::<ImageModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ImageLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The song staff pending an update
    async fn song_staff(&self, ctx: &Context<'_>) -> Result<Option<SongStaff>> {
        let Some(id) = self.0.target_of::<SongStaffModel>() else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SongStaffLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// Updated pivot field for song-staff or artist-member
    async fn alias(&self) -> Option<&str> {
        self.0.alias.as_deref()
    }

    /// Updated pivot field for song-staff or artist-member
    async fn r#as(&self) -> Option<&str> {
        self.0.r#as.as_deref()
    }

    /// Updated pivot field for song-staff
    async fn member_alias(&self) -> Option<&str> {
        self.0.member_alias.as_deref()
    }

    /// Updated pivot field for song-staff
    async fn member_as(&self) -> Option<&str> {
        self.0.member_as.as_deref()
    }

    /// Updated pivot field for artist-member
    async fn notes(&self) -> Option<&str> {
        self.0.notes.as_deref()
    }

    /// Updated pivot field for song-staff
    async fn role(&self) -> Option<&str> {
        self.0.role.as_deref()
    }

    /// Updated pivot field for song-staff or artist-member
    async fn relevance(&self) -> Option<i64> {
        self.0.relevance
    }

    /// The requested changes to the existing theme or a new theme
    async fn theme_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftTheme>> {
        let Some(id) = self.0.theme_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftThemeLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing entry or a new entry
    async fn entry_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftEntry>> {
        let Some(id) = self.0.entry_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftEntryLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing resource or a new resource
    async fn resource_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftExternalResource>> {
        let Some(id) = self.0.resource_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftResourceLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested changes to the existing synonym or a new synonym
    async fn synonym_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftSynonym>> {
        let Some(id) = self.0.synonym_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftSynonymLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested image
    async fn image_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftImage>> {
        let Some(id) = self.0.image_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftImageLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The song of the change, or the existing song to be associated
    async fn song(&self, ctx: &Context<'_>) -> Result<Option<Song>> {
        let Some(id) = self.0.target_of::<SongModel>().or(self.0.song_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SongLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested song
    async fn song_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftSong>> {
        let Some(id) = self.0.song_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftSongLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The group of the change, or the existing group to be associated
    async fn group(&self, ctx: &Context<'_>) -> Result<Option<ThemeGroup>> {
        let Some(id) = self.0.target_of::<ThemeGroupModel>().or(self.0.group_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeGroupLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested group
    async fn group_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftThemeGroup>> {
        let Some(id) = self.0.group_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftThemeGroupLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The artist of the change, or the existing artist to be associated
    async fn artist(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(id) = self.0.target_of::<ArtistModel>().or(self.0.artist_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested artist
    async fn artist_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftArtist>> {
        let Some(id) = self.0.artist_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The existing member to be associated
    async fn member(&self, ctx: &Context<'_>) -> Result<Option<Artist>> {
        let Some(id) = self.0.member_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<ArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested member
    async fn member_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftArtist>> {
        let Some(id) = self.0.member_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftArtistLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The series of the change, or the existing series to be associated
    async fn series(&self, ctx: &Context<'_>) -> Result<Option<Series>> {
        let Some(id) = self.0.target_of::<SeriesModel>().or(self.0.series_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<SeriesLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested series
    async fn series_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftSeries>> {
        let Some(id) = self.0.series_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftSeriesLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The studio of the change, or the existing studio to be associated
    async fn studio(&self, ctx: &Context<'_>) -> Result<Option<Studio>> {
        let Some(id) = self.0.target_of::<StudioModel>().or(self.0.studio_id) else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<StudioLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }

    /// The requested studio
    async fn studio_submission(&self, ctx: &Context<'_>) -> Result<Option<DraftStudio>> {
        let Some(id) = self.0.studio_submission_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<DraftStudioLoader>>();

        Ok(loader.load_one(id).await?.map(Into::into))
    }
}

impl From<SubmissionModel> for Submission {
    fn from(model: SubmissionModel) -> Self {
        Self {
            kind: model.kind(),
            changed_fields: model.changed_fields.clone().map(|fields| fields.0).unwrap_or_default(),
            anime_id: model.subject_of::<AnimeModel>(),
            anime_submission_id: model.draft_of::<DraftAnimeModel>(),
            artist_id: model.subject_of::<ArtistModel>(),
            artist_submission_id: model.draft_of::<DraftArtistModel>(),
            id: model.id,
            sources: model.sources.clone(),
            moderator_notes: model.moderator_notes.clone(),
            status: model.status,
            submitter_id: model.user_id,
            moderator_id: model.moderator_id,
            created_at: model.created_at,
            finished_at: model.finished_at,
        }
    }
}

impl From<SubmissionChangeModel> for SubmissionChange {
    fn from(model: SubmissionChangeModel) -> Self {
        Self(model)
    }
}

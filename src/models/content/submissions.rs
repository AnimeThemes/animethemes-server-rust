use laravel::db::{Condition, Json};
use laravel::model::{BelongsTo, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;

use crate::enums::{SubmissionChangeStatus, SubmissionStatus, SubmissionType};
use crate::models::auth::User;
use crate::models::content::{
    Anime, AnimeSeries, AnimeStudio, Artist, ArtistMember, DraftAnime, DraftArtist, DraftImage, Entry, Image, Resource,
    Series, Song, SongStaff, Studio, Synonym, Theme, ThemeGroup, ThemeStaff,
};

#[morph]
pub enum SubmissionSubject {
    Anime(Anime),
    Artist(Artist),
}

#[morph]
pub enum SubmissionDraft {
    Anime(DraftAnime),
    Artist(DraftArtist),
}

#[morph]
pub enum ChangeTarget {
    Anime(Anime),
    AnimeSeries(AnimeSeries),
    AnimeStudio(AnimeStudio),
    Theme(Theme),
    Entry(Entry),
    Resource(Resource),
    Synonym(Synonym),
    SongStaff(SongStaff),
    Image(Image),
    ArtistMember(ArtistMember),
    ThemeStaff(ThemeStaff),
    Song(Song),
    Artist(Artist),
    ThemeGroup(ThemeGroup),
    Series(Series),
    Studio(Studio),
}

#[model(table = "submissions")]
pub struct Submission {
    #[key]
    pub id: u64,

    /// User-provided sources for the submission
    pub sources: String,
    pub user_id: Option<u64>,

    /// Moderator notes
    pub moderator_notes: Option<String>,
    pub moderator_id: Option<u64>,
    pub status: SubmissionStatus,

    /// The published model the submission references
    pub subject_type: Option<MorphType<SubmissionSubject>>,
    pub subject_id: Option<u64>,

    /// The changes requested to the new/existing model
    pub draft_type: Option<MorphType<SubmissionDraft>>,
    pub draft_id: Option<u64>,

    /// The general fields the submitter changed or cleared
    pub changed_fields: Option<Json<Vec<String>>>,

    #[default]
    pub created_at: Timestamp,

    #[default]
    pub updated_at: Timestamp,

    pub finished_at: Option<Timestamp>,

    #[belongs_to(foreign_key = "user_id")]
    pub submitter: BelongsTo<Option<User>>,

    #[belongs_to(foreign_key = "moderator_id")]
    pub moderator: BelongsTo<Option<User>>,

    #[morph_to]
    pub subject: MorphTo<Option<SubmissionSubject>>,

    #[morph_to]
    pub draft: MorphTo<Option<SubmissionDraft>>,
}

impl Submission {
    pub fn kind(&self) -> Option<SubmissionType> {
        if self.draft_type.is_some_and(|draft| draft.is::<DraftAnime>())
            || self.subject_type.is_some_and(|subject| subject.is::<Anime>())
        {
            Some(SubmissionType::Anime)
        } else if self.draft_type.is_some_and(|draft| draft.is::<DraftArtist>())
            || self.subject_type.is_some_and(|subject| subject.is::<Artist>())
        {
            Some(SubmissionType::Artist)
        } else {
            None
        }
    }

    pub fn draft_of<M: laravel::model::Model>(&self) -> Option<u64>
    where
        SubmissionDraft: laravel::model::Variant<M>,
    {
        self.draft_id.filter(|_| self.draft_type == Some(MorphType::of::<M>()))
    }

    pub fn subject_of<M: laravel::model::Model>(&self) -> Option<u64>
    where
        SubmissionSubject: laravel::model::Variant<M>,
    {
        self.subject_id
            .filter(|_| self.subject_type == Some(MorphType::of::<M>()))
    }
}

impl SubmissionType {
    pub fn condition(self) -> Condition {
        let (draft, subject) = match self {
            Self::Anime => (MorphType::of::<DraftAnime>(), MorphType::of::<Anime>()),
            Self::Artist => (MorphType::of::<DraftArtist>(), MorphType::of::<Artist>()),
        };

        Submission::draft_type.eq(Some(draft)) | Submission::subject_type.eq(Some(subject))
    }
}

#[model(table = "submission_changes")]
pub struct SubmissionChange {
    #[key]
    pub id: u64,
    pub submission_id: u64,

    #[default]
    pub status: SubmissionChangeStatus,

    /// The change this one belongs to
    pub parent_id: Option<u64>,

    /// The published model the change targets
    pub target_type: MorphType<ChangeTarget>,
    pub target_id: Option<u64>,

    pub theme_id: Option<u64>,
    pub entry_id: Option<u64>,
    pub anime_submission_id: Option<u64>,
    pub theme_submission_id: Option<u64>,
    pub entry_submission_id: Option<u64>,
    pub resource_submission_id: Option<u64>,
    pub synonym_submission_id: Option<u64>,
    pub image_submission_id: Option<u64>,
    pub song_id: Option<u64>,
    pub song_submission_id: Option<u64>,
    pub group_id: Option<u64>,
    pub group_submission_id: Option<u64>,
    pub artist_id: Option<u64>,
    pub artist_submission_id: Option<u64>,
    pub member_id: Option<u64>,
    pub member_submission_id: Option<u64>,
    pub series_id: Option<u64>,
    pub series_submission_id: Option<u64>,
    pub studio_id: Option<u64>,
    pub studio_submission_id: Option<u64>,

    pub alias: Option<String>,
    pub r#as: Option<String>,
    pub member_alias: Option<String>,
    pub member_as: Option<String>,
    pub notes: Option<String>,
    pub role: Option<String>,
    pub relevance: Option<i64>,

    #[default]
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "image_submission_id")]
    pub image_submission: BelongsTo<Option<DraftImage>>,
}

impl SubmissionChange {
    pub fn target_of<M: laravel::model::Model>(&self) -> Option<u64>
    where
        ChangeTarget: laravel::model::Variant<M>,
    {
        self.target_id.filter(|_| self.target_type.is::<M>())
    }
}

pub(crate) async fn forget_targets<M: laravel::model::Model>(
    ids: impl laravel::model::ComparableList<Option<u64>>,
) -> laravel::Result<()>
where
    ChangeTarget: laravel::model::Variant<M>,
{
    SubmissionChange::query()
        .filter(SubmissionChange::target_type.eq(MorphType::of::<M>()))
        .filter(SubmissionChange::target_id.is_in(ids))
        .update()
        .target_id(None::<u64>)
        .await?;

    Ok(())
}

pub(crate) async fn forget_subject<M: laravel::model::Model>(id: u64) -> laravel::Result<()>
where
    SubmissionSubject: laravel::model::Variant<M>,
{
    Submission::query()
        .filter(Submission::subject_type.eq(MorphType::of::<M>()))
        .filter(Submission::subject_id.eq(id))
        .update()
        .subject_type(None::<MorphType<SubmissionSubject>>)
        .subject_id(None::<u64>)
        .await?;

    Ok(())
}

pub(crate) async fn forget_draft<M: laravel::model::Model>(id: u64) -> laravel::Result<()>
where
    SubmissionDraft: laravel::model::Variant<M>,
{
    Submission::query()
        .filter(Submission::draft_type.eq(MorphType::of::<M>()))
        .filter(Submission::draft_id.eq(id))
        .update()
        .draft_id(None::<u64>)
        .await?;

    Ok(())
}

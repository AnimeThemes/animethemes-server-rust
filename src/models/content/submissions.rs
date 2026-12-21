use laravel::db::Json;
use laravel::model::{BelongsTo, HasOne, model};
use laravel::time::Timestamp;

use crate::enums::{SubmissionStatus, SubmissionType};
use crate::models::auth::User;
use crate::models::content::{Anime, Artist, DraftAnime, DraftArtist, DraftImage};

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
    pub r#type: SubmissionType,

    /// The changes requested to the new/existing anime
    pub anime_submission_id: Option<u64>,
    /// The anime the submission references
    pub anime_id: Option<u64>,

    /// The changes requested to the existing artist
    pub artist_submission_id: Option<u64>,
    /// The artist the submission references
    pub artist_id: Option<u64>,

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

    #[belongs_to(foreign_key = "anime_id")]
    pub anime: BelongsTo<Option<Anime>>,

    #[belongs_to(foreign_key = "anime_submission_id")]
    pub anime_submission: BelongsTo<Option<DraftAnime>>,

    #[belongs_to(foreign_key = "artist_id")]
    pub artist: BelongsTo<Option<Artist>>,

    #[belongs_to(foreign_key = "artist_submission_id")]
    pub artist_submission: BelongsTo<Option<DraftArtist>>,
}

#[derive(Clone, Eq, PartialEq, Debug, Hash, serde::Serialize, serde::Deserialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionComparisonType {
    AnimeSeries,
    AnimeStudio,
    Theme,
    Entry,
    Resource,
    Synonym,
    SongStaff,
    Image,
    ArtistMember,
    ThemeStaff,
}

#[model(table = "submission_comparisons")]
pub struct SubmissionComparison {
    #[key]
    pub id: u64,
    pub submission_id: u64,

    pub r#type: SubmissionComparisonType,

    pub theme_id: Option<u64>,
    pub entry_id: Option<u64>,
    pub song_staff_id: Option<u64>,
    pub anime_series_id: Option<u64>,
    pub anime_studio_id: Option<u64>,
    pub resource_id: Option<u64>,
    pub synonym_id: Option<u64>,
    pub image_id: Option<u64>,
    pub artist_member_id: Option<u64>,
    pub theme_staff_id: Option<u64>,

    #[default]
    pub created_at: Timestamp,

    #[has_one(foreign_key = "comparison_id")]
    pub edge: HasOne<SubmissionEdge>,
}

#[model(table = "submission_edges")]
pub struct SubmissionEdge {
    #[key]
    pub id: u64,

    pub comparison_id: u64,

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

    #[belongs_to(foreign_key = "comparison_id")]
    pub comparison: BelongsTo<SubmissionComparison>,

    #[belongs_to(foreign_key = "image_submission_id")]
    pub image_submission: BelongsTo<Option<DraftImage>>,
}

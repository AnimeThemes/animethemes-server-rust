use laravel::model::{BelongsToMany, HasMany, Hooks, MorphMany, MorphRelation, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::artist_members::ArtistMemberPivot;
use crate::models::content::{Image, Resource, SongStaff, SubmissionEdge, Synonym};
use crate::search::documents::ArtistDocument;

#[model(table = "artists", morph = "artist", hooks, searchable(document = ArtistDocument))]
pub struct Artist {
    #[key]
    #[column("artist_id")]
    pub id: u64,
    pub slug: String,
    pub name: String,
    pub name_native: Option<String>,
    pub information: Option<String>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_many(Synonym::synonymable)]
    pub synonyms: MorphMany<Synonym>,

    #[has_many(foreign_key = "artist_id")]
    pub song_staff: HasMany<SongStaff>,

    #[has_many(foreign_key = "member_id")]
    pub member_song_staff: HasMany<SongStaff>,

    #[morph_many(Image::imageable)]
    pub images: MorphMany<Image>,

    #[morph_many(Resource::resourceable)]
    pub resources: MorphMany<Resource>,

    #[belongs_to_many(foreign_join_key = "artist_id", related_join_key = "member_id")]
    pub members: BelongsToMany<Artist, ArtistMemberPivot>,

    #[belongs_to_many(foreign_join_key = "member_id", related_join_key = "artist_id")]
    pub groups: BelongsToMany<Artist, ArtistMemberPivot>,
}

#[model(table = "draft_artist")]
pub struct DraftArtist {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub slug: Option<String>,
    pub name: Option<String>,
    pub name_native: Option<String>,
    pub information: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "artist_submission_id")]
    pub artist_edges: HasMany<SubmissionEdge>,

    #[has_many(foreign_key = "member_submission_id")]
    pub member_edges: HasMany<SubmissionEdge>,
}

impl Nameable for Artist {
    fn label(&self) -> &'static str {
        "Artist"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.name.clone())
    }
}

impl Hooks for Artist {
    async fn deleting(&self) -> laravel::Result<()> {
        for model in Synonym::query().filter(Synonym::synonymable.is(self)).get().await? {
            model.delete().await?;
        }

        for model in Resource::query().filter(Resource::resourceable.is(self)).get().await? {
            model.delete().await?;
        }

        for model in Image::query().filter(Image::imageable.is(self)).get().await? {
            model.delete().await?;
        }

        Ok(())
    }
}

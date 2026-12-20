use laravel::model::{BelongsToMany, HasMany, MorphMany, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::artist_members::ArtistMemberPivot;
use crate::models::content::{Image, Resource, SongStaff, Synonym};
use crate::search::documents::ArtistDocument;

#[model(table = "artists", morph = "artist", searchable(document = ArtistDocument))]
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
    pub slug: Option<String>,
    pub name: Option<String>,
    pub name_native: Option<String>,
    pub information: Option<String>,
    #[default]
    pub created_at: Timestamp,
}

impl Nameable for Artist {
    fn label(&self) -> &'static str {
        "Artist"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.name.clone())
    }
}

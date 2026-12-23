use laravel::model::{BelongsToMany, HasMany, Hooks, MorphMany, MorphRelation, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::artist_members::ArtistMemberPivot;
use crate::models::content::submissions::{forget_draft, forget_subject, forget_targets};
use crate::models::content::{ArtistMember, Image, Resource, SongStaff, SubmissionChange, Synonym, ThemeStaff};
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

#[model(table = "draft_artist", hooks)]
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
    pub artist_changes: HasMany<SubmissionChange>,

    #[has_many(foreign_key = "member_submission_id")]
    pub member_changes: HasMany<SubmissionChange>,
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
        forget_targets::<Artist>([self.id]).await?;

        forget_subject::<Artist>(self.id).await?;

        forget_targets::<SongStaff>(
            SongStaff::query()
                .filter(SongStaff::artist_id.eq(self.id) | SongStaff::member_id.eq(Some(self.id)))
                .select_column(SongStaff::id),
        )
        .await?;

        forget_targets::<ArtistMember>(
            ArtistMember::query()
                .filter(ArtistMember::artist_id.eq(self.id) | ArtistMember::member_id.eq(self.id))
                .select_column(ArtistMember::id),
        )
        .await?;

        forget_targets::<ThemeStaff>(
            ThemeStaff::query()
                .filter(ThemeStaff::artist_id.eq(self.id))
                .select_column(ThemeStaff::id),
        )
        .await?;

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

impl Hooks for DraftArtist {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_draft::<DraftArtist>(self.id).await?;

        Ok(())
    }
}

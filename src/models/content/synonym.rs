use laravel::model::{HasMany, Hooks, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, Artist, SubmissionChange};

#[morph]
pub enum SynonymableType {
    Anime(Anime),
    Artist(Artist),
}

#[model(table = "synonyms", morph = "synonym", hooks)]
pub struct Synonym {
    #[key]
    #[column("synonym_id")]
    pub id: u64,
    pub language: Option<String>,
    pub synonymable_type: MorphType<SynonymableType>,
    pub synonymable_id: u64,
    pub text: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_to]
    pub synonymable: MorphTo<SynonymableType>,
}

#[model(table = "draft_synonyms")]
pub struct DraftSynonym {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub language: Option<String>,
    pub text: Option<String>,

    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "synonym_submission_id")]
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Synonym {
    fn label(&self) -> &'static str {
        "Synonym"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.text.clone())
    }
}

impl Nameable for SynonymableType {
    fn label(&self) -> &'static str {
        match self {
            Self::Anime(model) => model.label(),
            Self::Artist(model) => model.label(),
        }
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        match self {
            Self::Anime(model) => model.get_name().await,
            Self::Artist(model) => model.get_name().await,
        }
    }
}

impl Hooks for Synonym {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Synonym>([self.id]).await?;

        Ok(())
    }
}

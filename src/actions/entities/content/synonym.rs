use async_graphql::{InputObject, OneofObject};
use laravel::auth::Authorizable;
use laravel::validation::__private::{Decoded, Project, ProjectContext, project_json};
use laravel::validation::{InputValue, Validate};
use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Anime, Artist, DraftSynonym, SubmissionChange, Synonym};
use crate::policies::content::synonym::SynonymPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(OneofObject, Copy, Clone, Serialize, Deserialize)]
pub enum SynonymableType {
    Anime(u64),
    Artist(u64),
}

impl Project for SynonymableType {
    fn project<'a>(&'a self, _raw: Option<&'a InputValue>, _ctx: &ProjectContext) -> Decoded<'a> {
        project_json(self)
    }
}

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSynonymInput")]
pub struct SaveSynonymInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    pub entity: Option<SynonymableType>,

    pub submission_entity: Option<SynonymableType>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub text: Option<String>,

    #[validate(min_length(1), max_length(50))]
    pub language: Sometimes<Option<String>>,
}

pub struct SaveSynonymAction;

impl SaveSynonymAction {
    pub async fn save(id: Option<u64>, mut input: SaveSynonymInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(Synonym::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Synonym>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(id: Option<u64>, input: SaveSynonymInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<Synonym>(&submission, input.change_id).await?;

        let current = match id {
            Some(id) => Some(Synonym::find_or_fail(id).await?),
            None => None,
        };

        let owner = current.as_ref().map(|synonym| {
            if synonym.synonymable_type.is::<Anime>() {
                SynonymableType::Anime(synonym.synonymable_id)
            } else {
                SynonymableType::Artist(synonym.synonymable_id)
            }
        });

        let edge = match input.entity.or(owner) {
            Some(SynonymableType::Anime(_id)) => SubmissionChange::create(),
            Some(SynonymableType::Artist(id)) => SubmissionChange::create().artist_id(Some(id)),
            None => SubmissionChange::create(),
        };

        let edge = match input.submission_entity {
            Some(SynonymableType::Anime(_id)) => edge,
            Some(SynonymableType::Artist(id)) => edge.artist_submission_id(Some(id)),
            None => edge,
        };

        let values = DraftSynonym::create()
            .submission_id(submission.id)
            .text(input.text)
            .when_defined(input.language, |b, v| b.language(v));

        let draft = match existing.as_ref().and_then(|edge| edge.synonym_submission_id) {
            Some(id) => DraftSynonym::update_or_create(DraftSynonym::id.eq(id), values).await?,
            None => values.await?,
        };

        save_change::<Synonym>(&submission, existing, id, edge.synonym_submission_id(Some(draft.id))).await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(
        synonym: Option<Synonym>,
        input: SaveSynonymInput,
        user: &User,
    ) -> Result<Synonym, AppError> {
        user.authorize(SynonymPolicy::create, ()).await?;

        let values = Synonym::create()
            .when_some(input.text, |b, v| b.text(v))
            .when_defined(input.language, |b, v| b.language(v));

        let values = match input.entity {
            Some(SynonymableType::Anime(id)) => {
                let anime = Anime::find_or_fail(id).await?;
                values.synonymable(&anime)
            }
            Some(SynonymableType::Artist(id)) => {
                let artist = Artist::find_or_fail(id).await?;
                values.synonymable(&artist)
            }
            None => values,
        };

        let synonym = match synonym {
            Some(synonym) => Synonym::update_or_create(Synonym::id.eq(synonym.id), values).await?,
            None => values.await?,
        };

        Ok(synonym)
    }

    pub async fn delete(synonym: Synonym, _user: &User) -> Result<(), AppError> {
        synonym.delete().await?;

        Ok(())
    }
}

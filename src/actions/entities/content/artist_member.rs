use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::ArtistMember;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveArtistMemberInput")]
pub struct SaveArtistMemberInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub artist_id: Option<u64>,

    #[validate(required_without(id))]
    pub submission_artist_id: Option<u64>,

    #[validate(required_without(id))]
    pub member_id: Option<u64>,

    #[validate(required_without(id))]
    pub submission_member_id: Option<u64>,

    #[validate(min_length(1), max_length(192))]
    pub alias: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(192))]
    pub r#as: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(192))]
    pub notes: Sometimes<Option<String>>,
}

pub struct SaveArtistMemberAction;

impl SaveArtistMemberAction {
    pub async fn save(
        artistmember: Option<ArtistMember>,
        mut input: SaveArtistMemberInput,
        _user: &User,
    ) -> Result<ArtistMember, AppError> {
        input.id = artistmember.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = ArtistMember::create()
            .when_some(input.artist_id, |b, v| b.artist_id(v))
            .when_some(input.member_id, |b, v| b.member_id(v));

        let artistmember = match artistmember {
            Some(artistmember) => ArtistMember::update_or_create(ArtistMember::id.eq(artistmember.id), values).await?,
            None => values.await?,
        };

        Ok(artistmember)
    }

    pub async fn delete(artistmember: ArtistMember, _user: &User) -> Result<(), AppError> {
        artistmember.delete().await?;

        Ok(())
    }
}

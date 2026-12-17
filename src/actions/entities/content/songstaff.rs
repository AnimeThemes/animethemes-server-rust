use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::SongStaff;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSongStaffInput")]
pub struct SaveSongStaffInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub song_id: Option<u64>,

    pub submission_song_id: Option<u64>,

    #[validate(required_without(id))]
    pub artist_id: Option<u64>,

    pub submission_artist_id: Option<u64>,

    pub member_id: Sometimes<Option<u64>>,

    pub submission_member_id: Option<u64>,

    #[validate(min_length(1), max_length(192))]
    pub role: Option<String>,

    #[validate(min_length(1), max_length(192))]
    pub alias: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(192))]
    pub r#as: Sometimes<Option<String>>,

    pub relevance: Option<i64>,
}

pub struct SaveSongStaffAction;

impl SaveSongStaffAction {
    pub async fn save(
        staff: Option<SongStaff>,
        mut input: SaveSongStaffInput,
        _user: &User,
    ) -> Result<SongStaff, AppError> {
        input.id = staff.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = SongStaff::create()
            .when_some(input.song_id, |b, v| b.song_id(v))
            .when_some(input.artist_id, |b, v| b.artist_id(v))
            .when_some(input.role, |b, v| b.role(v))
            .when_some(input.relevance, |b, v| b.relevance(v))
            .when_defined(input.member_id, |b, v| b.member_id(v))
            .when_defined(input.alias, |b, v| b.alias(v))
            .when_defined(input.r#as, |b, v| b.r#as(v));

        let staff = match staff {
            Some(staff) => SongStaff::update_or_create(SongStaff::id.eq(staff.id), values).await?,
            None => values.await?,
        };

        Ok(staff)
    }

    pub async fn delete(staff: SongStaff, _user: &User) -> Result<(), AppError> {
        staff.delete().await?;

        Ok(())
    }
}

use async_graphql::MergedObject;

use crate::graphql::mutations::admin::announcement::AnnouncementMutation;
use crate::graphql::mutations::admin::featuredtheme::FeaturedThemeMutation;
use crate::graphql::mutations::auth::AuthMutation;
use crate::graphql::mutations::content::anime::AnimeMutation;
use crate::graphql::mutations::content::anime_series::AnimeSeriesMutation;
use crate::graphql::mutations::content::anime_studio::AnimeStudioMutation;
use crate::graphql::mutations::content::artist::ArtistMutation;
use crate::graphql::mutations::content::artist_member::ArtistMemberMutation;
use crate::graphql::mutations::content::audio::AudioMutation;
use crate::graphql::mutations::content::entry::EntryMutation;
use crate::graphql::mutations::content::entryvideo::EntryVideoMutation;
use crate::graphql::mutations::content::image::ImageMutation;
use crate::graphql::mutations::content::resource::ResourceMutation;
use crate::graphql::mutations::content::series::SeriesMutation;
use crate::graphql::mutations::content::song::SongMutation;
use crate::graphql::mutations::content::songstaff::SongStaffMutation;
use crate::graphql::mutations::content::studio::StudioMutation;
use crate::graphql::mutations::content::submission::SubmissionMutation;
use crate::graphql::mutations::content::synonym::SynonymMutation;
use crate::graphql::mutations::content::theme::ThemeMutation;
use crate::graphql::mutations::content::themegroup::ThemeGroupMutation;
use crate::graphql::mutations::content::themestaff::ThemeStaffMutation;
use crate::graphql::mutations::content::video::VideoMutation;
use crate::graphql::mutations::content::videoscript::VideoScriptMutation;
use crate::graphql::mutations::document::page::PageMutation;
use crate::graphql::mutations::list::playlist::PlaylistMutation;
use crate::graphql::mutations::list::track::PlaylistTrackMutation;
use crate::graphql::mutations::user::favorite::FavoriteMutation;
use crate::graphql::mutations::user::watch::WatchMutation;

#[derive(MergedObject, Default)]
pub struct AdminMutations(AnnouncementMutation, FeaturedThemeMutation);

#[derive(MergedObject, Default)]
pub struct ContentMutations(
    AnimeMutation,
    AnimeSeriesMutation,
    AnimeStudioMutation,
    ArtistMutation,
    ArtistMemberMutation,
    AudioMutation,
    EntryMutation,
    EntryVideoMutation,
    ImageMutation,
    ResourceMutation,
    SeriesMutation,
    SongMutation,
    SongStaffMutation,
    StudioMutation,
    SubmissionMutation,
    SynonymMutation,
    ThemeMutation,
    ThemeGroupMutation,
    ThemeStaffMutation,
    VideoMutation,
    VideoScriptMutation,
);

#[derive(MergedObject, Default)]
pub struct ListMutations(PlaylistMutation, PlaylistTrackMutation);

#[derive(MergedObject, Default)]
pub struct UserMutations(FavoriteMutation, WatchMutation);

#[derive(MergedObject, Default)]
pub struct Mutation(
    AdminMutations,
    AuthMutation,
    ContentMutations,
    PageMutation,
    ListMutations,
    UserMutations,
);

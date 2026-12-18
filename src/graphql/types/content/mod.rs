pub mod anime;
pub mod anime_series;
pub mod anime_studios;
pub mod artist;
pub mod artist_member;
pub mod audio;
pub mod entry;
pub mod entry_video;
pub mod image;
pub mod imageable;
pub mod resource;
pub mod resourceable;
pub mod series;
pub mod song;
pub mod song_staff;
pub mod studio;
pub mod submissions;
pub mod synonym;
pub mod theme;
pub mod theme_staff;
pub mod themegroup;
pub mod video;
pub mod videoscript;

#[derive(async_graphql::SimpleObject)]
pub struct SavedContent {
    pub id: u64,
}

use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum ResourceSite {
    OfficialSite = 0,

    X = 1,

    Anidb = 2,

    Anilist = 3,

    #[graphql(deprecation = "No longer actively maintained")]
    AnimePlanet = 4,

    #[graphql(deprecation = "No longer actively maintained")]
    ANN = 5,

    #[graphql(deprecation = "No longer actively maintained")]
    Kitsu = 6,

    MAL = 7,

    #[graphql(deprecation = "No longer actively maintained")]
    Wiki = 8,

    Spotify = 9,

    YoutubeMusic = 10,

    Youtube = 11,

    AppleMusic = 12,

    AmazonMusic = 13,

    Crunchyroll = 14,

    Hidive = 15,

    Netflix = 16,

    DisneyPlus = 17,

    Hulu = 18,

    AmazonPrimeVideo = 19,

    Livechart = 20,
}

impl_enum_project!(
    ResourceSite,
    OfficialSite,
    X,
    Anidb,
    Anilist,
    AnimePlanet,
    ANN,
    Kitsu,
    MAL,
    Wiki,
    Spotify,
    YoutubeMusic,
    Youtube,
    AppleMusic,
    AmazonMusic,
    Crunchyroll,
    Hidive,
    Netflix,
    DisneyPlus,
    Hulu,
    AmazonPrimeVideo,
    Livechart,
);

impl Decode for ResourceSite {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::OfficialSite),
            1 => Ok(Self::X),
            2 => Ok(Self::Anidb),
            3 => Ok(Self::Anilist),
            4 => Ok(Self::AnimePlanet),
            5 => Ok(Self::ANN),
            6 => Ok(Self::Kitsu),
            7 => Ok(Self::MAL),
            8 => Ok(Self::Wiki),
            9 => Ok(Self::Spotify),
            10 => Ok(Self::YoutubeMusic),
            11 => Ok(Self::Youtube),
            12 => Ok(Self::AppleMusic),
            13 => Ok(Self::AmazonMusic),
            14 => Ok(Self::Crunchyroll),
            15 => Ok(Self::Hidive),
            16 => Ok(Self::Netflix),
            17 => Ok(Self::DisneyPlus),
            18 => Ok(Self::Hulu),
            19 => Ok(Self::AmazonPrimeVideo),
            20 => Ok(Self::Livechart),
            value => Err(laravel::Error::msg(format!("Invalid ResourceSite: {value}"))),
        }
    }
}

impl TryFrom<i32> for ResourceSite {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::OfficialSite),
            1 => Ok(Self::X),
            2 => Ok(Self::Anidb),
            3 => Ok(Self::Anilist),
            4 => Ok(Self::AnimePlanet),
            5 => Ok(Self::ANN),
            6 => Ok(Self::Kitsu),
            7 => Ok(Self::MAL),
            8 => Ok(Self::Wiki),
            9 => Ok(Self::Spotify),
            10 => Ok(Self::YoutubeMusic),
            11 => Ok(Self::Youtube),
            12 => Ok(Self::AppleMusic),
            13 => Ok(Self::AmazonMusic),
            14 => Ok(Self::Crunchyroll),
            15 => Ok(Self::Hidive),
            16 => Ok(Self::Netflix),
            17 => Ok(Self::DisneyPlus),
            18 => Ok(Self::Hulu),
            19 => Ok(Self::AmazonPrimeVideo),
            20 => Ok(Self::Livechart),
            _ => Err(value),
        }
    }
}

impl From<ResourceSite> for Value<'_> {
    fn from(value: ResourceSite) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&ResourceSite> for Value<'_> {
    fn from(value: &ResourceSite) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for ResourceSite {
    fn localize(&self) -> &str {
        match self {
            ResourceSite::OfficialSite => "Official Website",
            ResourceSite::X => "X",
            ResourceSite::Anidb => "aniDB",
            ResourceSite::Anilist => "AniList",
            ResourceSite::AnimePlanet => "Anime-Planet",
            ResourceSite::ANN => "Anime News Network",
            ResourceSite::Kitsu => "Kitsu",
            ResourceSite::MAL => "MyAnimeList",
            ResourceSite::Wiki => "Wiki",
            ResourceSite::Spotify => "Spotify",
            ResourceSite::YoutubeMusic => "Youtube Music",
            ResourceSite::Youtube => "Youtube",
            ResourceSite::AppleMusic => "Apple Music",
            ResourceSite::AmazonMusic => "Amazon Music",
            ResourceSite::Crunchyroll => "Crunchyroll",
            ResourceSite::Hidive => "HIDIVE",
            ResourceSite::Netflix => "Netflix",
            ResourceSite::DisneyPlus => "Disney Plus",
            ResourceSite::Hulu => "Hulu",
            ResourceSite::AmazonPrimeVideo => "Amazon Prime Video",
            ResourceSite::Livechart => "Livechart",
        }
    }
}

impl Nullable for ResourceSite {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

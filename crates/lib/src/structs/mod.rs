use serde::Deserialize;
use std::{path::PathBuf, str::FromStr};
use uuid::Uuid;

pub const STORAGE_PATH: &str = "/mnt/external-drive/streaming-service";
mod helpers;
#[derive(Debug)]
pub struct MediaEntry {
    pub uuid: Uuid,
    pub file_name: String,
    pub media_type: MediaType,

    pub source_path: PathBuf,
    pub relative_path: PathBuf,

    pub assets: Vec<MediaAssets>,
    pub seasons: Option<Vec<SeasonEntry>>,
}

#[derive(Debug)]
pub struct SeasonEntry {
    pub uuid: Uuid,
    pub title: Option<String>,
    pub season_number: u32,
    pub episodes: Vec<EpisodeEntry>,
    pub relative_path: PathBuf,
}

#[derive(Debug)]
pub struct EpisodeEntry {
    pub uuid: Uuid,
    pub title: String,
    pub episode_number: u32,
    pub source_path: PathBuf,
    pub relative_path: PathBuf,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum MediaType {
    Movie,
    Series,
}

impl FromStr for MediaType {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "movie" => Ok(MediaType::Movie),
            "series" => Ok(MediaType::Series),
            _ => Err(format!("Invalid media type: {value}")),
        }
    }
}

#[derive(Debug)]
pub struct MediaAssets {
    pub id: Uuid,
    pub filename: String,
    pub source_path: PathBuf,
    pub relative_path: PathBuf,
    pub(crate) asset_type: AssetType,
}

#[derive(Debug)]
pub(crate) enum AssetType {
    Poster,
    Cover,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BodyResponse {
    pub title: String,
    pub year: String,
    pub genre: String,
    pub director: String,
    pub writer: String,
    pub actors: String,
    pub plot: String,
    // rated: String,
    // released: String,
    // runtime: String,
    // language: String,
    // country: String,
    // awards: String,
    // poster: String,
    // ratings: Vec<Rating>,
    // metascore: String,

    // #[serde(rename = "imdbRating")]
    // imdb_rating: String,

    // #[serde(rename = "imdbVotes")]
    // imdb_votes: String,

    // #[serde(rename = "imdbID")]
    // imdb_id: String,
    // #[serde(rename = "Type")]
    // media_type: String,

    // dvd: String,
    // box_office: String,
    // production: String,
    // website: String,
    // response: String,
}

// #[derive(Debug, Deserialize)]
// struct Rating {
//     #[serde(rename = "Source")]
//     source: String,
//
//     #[serde(rename = "Value")]
//     value: String,
// }

impl AssetType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::Poster => "poster",
            Self::Cover => "cover",
        }
    }
}

impl MediaEntry {
    pub fn new(
        media_type: MediaType,
        source_path: PathBuf,
        media_title: &String,
        posters_dir: &PathBuf,
        covers_dir: &PathBuf,
    ) -> Self {
        let uuid = Uuid::new_v4();
        let uuid_prefix = uuid.simple().to_string()[..8].to_string();
        let slug = media_title
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
            .to_lowercase();

        let media_name = format!("{slug}-{uuid_prefix}");

        let media_type_path = match media_type {
            MediaType::Movie => "movies",
            MediaType::Series => "series",
        };

        let relative_path = PathBuf::from("media")
            .join(media_type_path)
            .join(&media_name);

        // let destination_path = match media_type {
        //     MediaType::Movie => PathBuf::from(format!("{STORAGE_PATH}/media/movies/{media_name}")),
        //     MediaType::Series => PathBuf::from(format!("{STORAGE_PATH}/media/series/{media_name}")),
        // };

        // Get assets ready with path and filename formated to be stored in the assets directory
        // scope it to drop the variables after this block
        let assets = helpers::prepare_assets([&posters_dir, &covers_dir], &media_name).unwrap();
        let seasons = match media_type {
            MediaType::Movie => None,
            MediaType::Series => {
                helpers::prepare_series_chapters(&source_path, &relative_path).ok()
            }
        };

        Self {
            media_type,
            source_path,
            file_name: media_name,
            uuid,
            relative_path,
            assets,
            seasons,
        }
    }
}

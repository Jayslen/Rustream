use crate::actions::STORAGE_PATH;
use regex::Regex;
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};
use uuid::Uuid;

use clap::{Parser, ValueEnum};

#[derive(Debug)]
pub struct MediaEntry {
    pub uuid: Uuid,
    pub file_name: String,
    pub media_type: MediaType,

    pub source_path: PathBuf,
    pub destination_path: PathBuf,

    pub assets: Vec<MediaAssets>,
    pub seasons: Option<Vec<SeasonEntry>>,
}

#[derive(Debug)]
pub struct SeasonEntry {
    pub uuid: Uuid,
    pub title: Option<String>,
    pub season_number: u32,
    pub episodes: Vec<EpisodeEntry>,
    pub destination_season: PathBuf,
}

#[derive(Debug)]
pub struct EpisodeEntry {
    pub uuid: Uuid,
    pub title: String,
    pub episode_number: u32,
    pub source_path: PathBuf,
    pub destination_path: PathBuf,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum MediaType {
    Movie,
    Series,
}

#[derive(Debug)]
pub struct MediaAssets {
    pub id: Uuid,
    pub filename: String,
    pub source_path: PathBuf,
    pub(crate) asset_type: AssetType,
}

#[derive(Debug)]
pub(crate) enum AssetType {
    Poster,
    Cover,
}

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

        let destination_path = match media_type {
            MediaType::Movie => PathBuf::from(format!("{STORAGE_PATH}/media/movies/{media_name}")),
            MediaType::Series => PathBuf::from(format!("{STORAGE_PATH}/media/series/{media_name}")),
        };

        // Get assets ready with path and filename formated to be stored in the assets directory
        // scope it to drop the variables after this block
        let assets = prepare_assets([&posters_dir, &covers_dir], &media_name).unwrap();
        let seasons = match media_type {
            MediaType::Movie => None,
            MediaType::Series => prepare_series_chapters(&source_path, &destination_path).ok(),
        };

        Self {
            media_type,
            source_path,
            file_name: media_name,
            uuid: Uuid::new_v4(),
            destination_path,
            assets,
            seasons,
        }
    }
}

// Prepare assets for copying to the destination directories
// with its uuid to add it then in db
fn prepare_assets(assets_dir: [&PathBuf; 2], media_name: &String) -> io::Result<Vec<MediaAssets>> {
    let mut assets = Vec::new();

    for path in assets_dir {
        for (index, entry) in fs::read_dir(path)?.enumerate() {
            let entry = entry?;
            let source_path = entry.path();
            let asset_type = if path.ends_with("posters") {
                AssetType::Poster
            } else {
                AssetType::Cover
            };

            let asset_type_str = match asset_type {
                AssetType::Poster => "poster",
                AssetType::Cover => "cover",
            };

            // Ignore directories
            if !source_path.is_file() {
                continue;
            }

            let extension = source_path
                .extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("webp");

            let asset_id = Uuid::new_v4();

            // Example: la-la-land-2016-a81f29c4-poster-01.jpg
            let filename = format!("{media_name}-{asset_type_str}-{:02}.{extension}", index + 1);

            assets.push(MediaAssets {
                id: asset_id,
                filename,
                source_path,
                asset_type: match asset_type {
                    AssetType::Poster => AssetType::Poster,
                    AssetType::Cover => AssetType::Cover,
                },
            });
        }
    }

    Ok(assets)
}

pub fn prepare_series_chapters(
    media_source_path: &Path,
    media_destination_path: &Path,
) -> io::Result<Vec<SeasonEntry>> {
    if !media_source_path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Provided path is not a directory",
        ));
    }

    let season_regex = Regex::new(r"(?i)^season[\s_-]*(\d+)(?:\s*-\s*(.+))?$")
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

    let episode_regex = Regex::new(r"(?i)^S(\d+)E(\d+)\s*-\s*(.+)$")
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

    let mut seasons = Vec::new();

    for entry in fs::read_dir(media_source_path)? {
        let entry = entry?;
        let season_path = entry.path();

        if !season_path.is_dir() {
            continue;
        }

        let season_folder = season_path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "Invalid season folder name")
            })?;

        // Extract season number and optional title.
        let captures = season_regex.captures(season_folder).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Invalid season folder name: {season_folder}"),
            )
        })?;

        let season_number: u32 = captures[1]
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

        let season_title = captures
            .get(2)
            .map(|title| title.as_str().trim().to_string());

        let destination_season_path = media_destination_path
            .join("seasons")
            .join(format!("season-{season_number:02}"));

        let mut episodes = Vec::new();
        for episode_entry in fs::read_dir(&season_path)? {
            let episode_entry = episode_entry?;
            let episode_path = episode_entry.path();

            if !episode_path.is_file() {
                continue;
            }

            let file_name = episode_path
                .file_stem()
                .and_then(|name| name.to_str())
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "Invalid episode filename")
                })?;

            // Extract season number, episode number and title.
            let captures = episode_regex.captures(file_name).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Invalid episode filename: {file_name}"),
                )
            })?;

            let file_season: u32 = captures[1]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

            let episode_number: u32 = captures[2]
                .parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

            let episode_title = captures[3].trim().to_string();

            // Ensure the episode belongs to the current season.
            if file_season != season_number {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "Episode {file_name} belongs to season {file_season}, \
                         but is inside season {season_number}"
                    ),
                ));
            }

            let destination_path = destination_season_path.join(episode_path.file_name().unwrap());

            episodes.push(EpisodeEntry {
                uuid: Uuid::new_v4(),
                episode_number,
                title: episode_title,
                source_path: episode_path,
                destination_path,
            });
        }

        // Keep episodes ordered by episode number.
        episodes.sort_by_key(|episode| episode.episode_number);

        seasons.push(SeasonEntry {
            uuid: Uuid::new_v4(),
            title: season_title,
            season_number,
            episodes,
            destination_season: destination_season_path,
        });
    }

    // Keep seasons ordered by season number.
    seasons.sort_by_key(|season| season.season_number);

    Ok(seasons)
}

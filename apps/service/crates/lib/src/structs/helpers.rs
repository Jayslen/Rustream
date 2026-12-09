use regex::Regex;
use std::{
    fs::{self},
    io,
    path::{Path, PathBuf},
};
use uuid::Uuid;

use crate::structs::{AssetType, EpisodeEntry, MediaAssets, SeasonEntry};

// Prepare assets for copying to the destination directories
// with its uuid to add it then in db
pub fn prepare_assets(
    assets_dir: [&PathBuf; 2],
    media_name: &String,
) -> io::Result<Vec<MediaAssets>> {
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

            let relative_path = PathBuf::from(format!("assets/{media_name}"))
                .join(asset_type_str)
                .join(&filename);

            assets.push(MediaAssets {
                id: asset_id,
                filename,
                source_path,
                relative_path,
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
    media_relative_path: &Path,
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

        let relative_season_path = media_relative_path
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

            let episode_relative_path =
                relative_season_path.join(episode_path.file_name().unwrap());

            episodes.push(EpisodeEntry {
                uuid: Uuid::new_v4(),
                episode_number,
                title: episode_title,
                source_path: episode_path,
                relative_path: episode_relative_path,
            });
        }

        // Keep episodes ordered by episode number.
        episodes.sort_by_key(|episode| episode.episode_number);

        seasons.push(SeasonEntry {
            uuid: Uuid::new_v4(),
            title: season_title,
            season_number,
            episodes,
            relative_path: relative_season_path,
        });
    }

    // Keep seasons ordered by season number.
    seasons.sort_by_key(|season| season.season_number);

    Ok(seasons)
}

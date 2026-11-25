use crate::actions::STORAGE_PATH;
use std::{
    fs, io,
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
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub enum MediaType {
    Movie,
    Series,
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
        Self {
            media_type,
            source_path,
            file_name: media_name,
            uuid: Uuid::new_v4(),
            destination_path,
            assets,
        }
    }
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

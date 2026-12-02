use std::fs;

use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::{build_destination_path, get_config, structs::MediaEntry};

pub fn insert(
    transaction: &Transaction,
    media: &MediaEntry,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let title_id = media.uuid.to_string();
    let config = get_config();
    if let Some(seasons) = &media.seasons {
        for season in seasons {
            let season_id = season.uuid.to_string();
            transaction.execute(
                "INSERT INTO seasons (id, series_id, season_number, title, created_at) VALUES (?1, ?2, ?3, ?4, CURRENT_TIMESTAMP)",
                params![season_id, title_id, season.season_number, season.title],
            ).map_err(|e| {
                eprintln!("Error inserting season: {}", e);
                e
            })?;

            for episode in &season.episodes {
                let episode_id = episode.uuid.to_string();
                let episode_file_id = Uuid::new_v4().to_string();
                let episode_title = episode.title.to_string();
                let episode_path =
                    build_destination_path(&config.storage_path, &episode.relative_path);
                let episode_file_name = episode_path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or_default();
                let episode_file_size = fs::metadata(&episode_path)?.len();
                let episode_container = episode_path
                    .extension()
                    .and_then(|extension| extension.to_str());

                transaction.execute(
                    "INSERT INTO media_files (id, path, file_name, file_size, container) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![episode_file_id, episode_path.to_str(), episode_file_name, episode_file_size as i64, episode_container],
                )?;

                transaction.execute(
                    "INSERT INTO episodes (id, season_id, series_id, media_file_id, episode_number, title)
                    VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![episode_id, season_id, title_id, episode_file_id, episode.episode_number, episode_title],
                )?;
            }
        }
    }

    println!(
        "Inserted series with title_id in database: {} and {} seasons",
        title_id,
        media.seasons.as_ref().map_or(0, |s| s.len())
    );

    Ok(())
}

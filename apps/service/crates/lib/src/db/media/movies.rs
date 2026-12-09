use rusqlite::{Transaction, params};
use std::{fs, os::unix::fs::MetadataExt};
use uuid::Uuid;

use crate::{build_destination_path, get_config, structs::MediaEntry};

pub fn insert(
    transaction: &Transaction,
    media: &MediaEntry,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let config = get_config();
    let media_file_id = Uuid::new_v4().to_string();
    let media_path = build_destination_path(&config.storage_path, &media.relative_path);

    let file_name = media_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let file_size = fs::metadata(&media_path)?.size();
    let container = media_path
        .extension()
        .and_then(|extension| extension.to_str());
    let title_id = media.uuid.to_string();

    transaction.execute(
        "INSERT INTO media_files (id, path, file_name, file_size, container) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![media_file_id, media_path.to_str(), file_name, file_size as i64, container],
    )?;
    transaction.execute(
        "INSERT INTO movies (title_id, media_file_id) VALUES (?1, ?2)",
        params![title_id, media_file_id],
    )?;

    println!(
        "Inserted movie with title_id in database: {} and media_file_id: {}",
        title_id, media_file_id
    );

    Ok(())
}

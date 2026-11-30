use rusqlite::{Transaction, params};
use std::{fs, os::unix::fs::MetadataExt};
use uuid::Uuid;

use crate::structs::MediaEntry;

pub fn insert(
    transaction: &Transaction,
    media: &MediaEntry,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let media_file_id = Uuid::new_v4().to_string();
    let media_path = media.destination_path.to_string_lossy().into_owned();
    let file_name = media
        .destination_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let file_size = fs::metadata(&media.destination_path)?.size();
    let container = media
        .destination_path
        .extension()
        .and_then(|extension| extension.to_str());
    let title_id = media.uuid.to_string();

    transaction.execute(
        "INSERT INTO media_files (id, path, file_name, file_size, container) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![media_file_id, media_path, file_name, file_size as i64, container],
    )?;
    transaction.execute(
        "INSERT INTO movies (title_id, media_file_id) VALUES (?1, ?2)",
        params![title_id, media_file_id],
    )?;

    Ok(())
}

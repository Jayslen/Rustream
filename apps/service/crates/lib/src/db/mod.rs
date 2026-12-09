use std::{error::Error, fs, path::Path};

use rusqlite::Connection;

use crate::{
    get_config,
    structs::{BodyResponse, MediaEntry},
};

mod assets;
mod helpers;
mod media;
mod metadata;

// Add a movie and all related records in one transaction.
pub fn insert_media(
    media_entry: &MediaEntry,
    details: &BodyResponse,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let config = get_config();

    if let Some(parent) = Path::new(&config.database_path).parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let title_id = media_entry.uuid.to_string();

    let mut connection = Connection::open(&config.database_path)?;
    let transaction = connection.transaction()?;

    // connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    // connection.execute_batch(include_str!("../../server/db/streaming_service_schema.sql"))?;

    media::insert(&transaction, &media_entry, details).map_err(|e| {
        eprintln!("Error adding media to database: {}", e);
        e
    })?;

    assets::insert(&transaction, &media_entry).map_err(|e| {
        eprintln!("Error adding assets to database: {}", e);
        e
    })?;

    metadata::genres::insert(&transaction, &title_id, &details.genre)?;
    metadata::credits::insert(&transaction, &title_id, "director", &details.director)?;
    metadata::credits::insert(&transaction, &title_id, "writer", &details.writer)?;
    metadata::credits::insert(&transaction, &title_id, "actor", &details.actors)?;

    transaction.commit().map_err(|e| {
        eprintln!("Error committing transaction: {}", e);
        e
    })?;

    Ok(())
}

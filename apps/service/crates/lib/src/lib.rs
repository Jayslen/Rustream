use std::path::PathBuf;
use std::sync::OnceLock;

use crate::{
    config::ImportConfig,
    structs::{BodyResponse, MediaEntry},
};

mod config;
mod db;
mod fs;
pub mod structs;

static CONFIG: OnceLock<ImportConfig> = OnceLock::new();

pub fn get_config() -> &'static ImportConfig {
    CONFIG.get_or_init(|| ImportConfig::from_env())
}

pub fn add_media(
    media: &MediaEntry,
    details: &BodyResponse,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::insert_media(media)?;
    db::insert_media(media, &details).unwrap();
    Ok(())
}

#[cfg(test)]
mod tests {}

fn build_destination_path(storage_path: &PathBuf, relative: &PathBuf) -> PathBuf {
    storage_path.join(relative)
}

use crate::structs::{BodyResponse, MediaEntry};

mod db;
mod fs;
pub mod structs;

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

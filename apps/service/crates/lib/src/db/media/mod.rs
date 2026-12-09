use rusqlite::{Transaction, params};
use std::error::Error;

use crate::{
    db::helpers,
    structs::{BodyResponse, MediaEntry, MediaType},
};

mod movies;
mod series;

pub fn insert(
    transaction: &Transaction,
    media: &MediaEntry,
    details: &BodyResponse,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let title_id = media.uuid.to_string();
    let release_year = helpers::parse_year(&details.year);
    let title_type = match media.media_type {
        MediaType::Movie => "movie",
        MediaType::Series => "series",
    };
    transaction.execute(
        "INSERT INTO titles (id, type, title, plot, release_year)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            title_id,
            title_type,
            details.title,
            details.plot,
            release_year
        ],
    )?;

    match media.media_type {
        MediaType::Movie => {
            movies::insert(&transaction, &media)?;
        }
        MediaType::Series => {
            series::insert(&transaction, &media)?;
        }
    }

    Ok(())
}

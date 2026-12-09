use std::error::Error;

use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::{db::helpers, get_config, structs::MediaEntry};

pub fn insert(
    transaction: &Transaction<'_>,
    media: &MediaEntry,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    // Array to set position to each image_type
    let mut positions = [0_i64; 2];
    let mut primaries = [false; 2];

    let config = get_config();

    let title_id = media.uuid.to_string();
    let assets = &media.assets;

    // Create batch insertion in future
    for asset in assets {
        let image_type = asset.asset_type.as_str();
        //Select the img_type index to work with
        let type_index = if image_type == "poster" { 0 } else { 1 };
        let image_id = asset.id.to_string();
        let img_src = crate::build_destination_path(&config.storage_path, &asset.relative_path);
        transaction.execute(
            "INSERT INTO images (id, path, mime_type) VALUES (?1, ?2, ?3)",
            params![
                image_id,
                img_src.to_str(),
                helpers::mime_type(&asset.source_path)
            ],
        )?;
        transaction.execute(
            "INSERT INTO title_images (id, title_id, image_id, image_type, is_primary, position) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![Uuid::new_v4().to_string(), title_id, image_id, image_type,
                (!primaries[type_index]) as i64, positions[type_index]],
        )?;
        // Update after insert
        positions[type_index] += 1;
        primaries[type_index] = true;
    }

    println!(
        "Inserted {} images in database for title_id {}",
        assets.len(),
        title_id
    );

    Ok(())
}

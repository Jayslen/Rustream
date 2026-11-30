use crate::structs::{MediaEntry, MediaType, STORAGE_PATH};
use std::{path::Path, thread};

mod assets;
mod movies;
mod series;

pub fn insert_media(media: &MediaEntry) -> Result<(), Box<dyn std::error::Error>> {
    // SEGMENT Series and Movies
    let root = Path::new(STORAGE_PATH);

    let media_type_path = if matches!(media.media_type, MediaType::Movie) {
        "movies"
    } else {
        "series"
    };
    // let media_target = root.join(format!("media/{}", media_type_path));
    let assets_target = root
        .join(format!("assets/{}", media_type_path))
        .join(&media.file_name);

    let media_source = media.source_path.clone();
    let media_destination = media.destination_path.clone();

    let poster_destination = assets_target.join("posters");
    let cover_destination = assets_target.join("covers");

    thread::scope(|s| {
        let assets_thread = s.spawn(|| {
            assets::insert(&media.assets, &poster_destination, &cover_destination)?;
            println!(
                "Copied assets to {} and {}",
                poster_destination.display(),
                cover_destination.display()
            );

            Ok::<(), std::io::Error>(())
        });

        let media_thread = s.spawn(|| -> std::io::Result<()> {
            match media.media_type {
                MediaType::Movie => movies::insert(&media_source, &media_destination),
                MediaType::Series => series::insert(&media.seasons, &media_destination),
            }
        });
        media_thread.join().map_err(|_| "Movie thread panicked")??;
        assets_thread
            .join()
            .map_err(|_| "Assets thread panicked")??;

        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    Ok(())
}

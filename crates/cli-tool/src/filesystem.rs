use crate::types::media::{AssetType, MediaAssets, MediaEntry, MediaType, SeasonEntry};
use std::{
    fs, io,
    path::{Path, PathBuf},
    thread,
};

use crate::actions::STORAGE_PATH;

pub fn add_media(media: &MediaEntry) -> Result<(), Box<dyn std::error::Error>> {
    // SEGMENT Series and Movies
    let root = Path::new(STORAGE_PATH);

    let media_type_path = if matches!(media.media_type, MediaType::Movie) {
        "movies"
    } else {
        "series"
    };
    let media_target = root.join(format!("media/{}", media_type_path));
    let assets_target = root
        .join(format!("assets/{}", media_type_path))
        .join(&media.file_name);

    let media_source = media.source_path.clone();
    let media_destination = media.destination_path.clone();

    let poster_destination = assets_target.join("posters");
    let cover_destination = assets_target.join("covers");

    thread::scope(|s| {
        let assets_thread = s.spawn(|| {
            copy_assets(&media.assets, &poster_destination, &cover_destination)?;
            println!(
                "Copied assets to {} and {}",
                poster_destination.display(),
                cover_destination.display()
            );

            Ok::<(), std::io::Error>(())
        });

        let movie_thread = s.spawn(|| -> std::io::Result<()> {
            fs::create_dir_all(&media_target)?;
            match media.media_type {
                MediaType::Movie => copy_movies(&media_source, &media_destination),
                MediaType::Series => copy_series(&media.seasons, &media_destination),
            }
        });
        movie_thread.join().map_err(|_| "Movie thread panicked")??;

        assets_thread
            .join()
            .map_err(|_| "Assets thread panicked")??;

        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    Ok(())
}

fn copy_assets(
    assets: &[MediaAssets],
    cover_destination: &PathBuf,
    poster_destination: &PathBuf,
) -> std::io::Result<()> {
    for asset in assets {
        let destination = match asset.asset_type {
            AssetType::Poster => poster_destination.join(&asset.filename),
            AssetType::Cover => cover_destination.join(&asset.filename),
        };

        println!(
            "Copying asset from {} to {}",
            asset.source_path.display(),
            destination.display()
        );

        fs::create_dir_all(destination.parent().unwrap())?;
        fs::copy(&asset.source_path, &destination)?;
    }

    Ok(())
}

fn copy_movies(media_source_path: &PathBuf, destination_path: &PathBuf) -> std::io::Result<()> {
    fs::create_dir_all(media_source_path)?;
    fs::copy(&media_source_path, destination_path)?;
    println!(
        "Copied movie from {} to {}",
        media_source_path.display(),
        destination_path.display()
    );
    Ok(())
}

fn copy_series(
    seasons_entry: &Option<Vec<SeasonEntry>>,
    destination_path: &PathBuf,
) -> std::io::Result<()> {
    if let Some(seasons) = seasons_entry {
        for season in seasons {
            fs::create_dir_all(&season.destination_season).map_err(|e| {
                io::Error::new(
                    e.kind(),
                    format!(
                        "Failed to create directory on series {}: {}",
                        destination_path.display(),
                        e
                    ),
                )
            })?;

            for chapter in &season.episodes {
                let chapter_source = chapter.source_path.clone();
                fs::copy(&chapter_source, &chapter.destination_path).map_err(|e| {
                    io::Error::new(
                        e.kind(),
                        format!(
                            "Failed to copy chapter from {} to {}: {}",
                            chapter_source.display(),
                            chapter.destination_path.display(),
                            e
                        ),
                    )
                })?;
                println!(
                    "Copied chapter from {} to {}",
                    chapter_source.display(),
                    chapter.destination_path.display()
                );
            }
        }
    }

    Ok(())
}

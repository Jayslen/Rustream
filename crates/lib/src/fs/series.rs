use std::{fs, io, path::PathBuf};

use crate::structs::SeasonEntry;

pub fn insert(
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

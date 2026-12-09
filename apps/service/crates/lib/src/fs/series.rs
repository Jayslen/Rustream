use std::{fs, io, path::PathBuf};

use crate::structs::SeasonEntry;

pub fn insert(
    seasons_entry: &Option<Vec<SeasonEntry>>,
    destination_path: &PathBuf,
) -> std::io::Result<()> {
    if let Some(seasons) = seasons_entry {
        for season in seasons {
            let season_destination = destination_path.join(&season.relative_path);
            fs::create_dir_all(&season_destination).map_err(|e| {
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
                let chapter_source = &chapter.source_path;
                let chapter_destination = destination_path.join(&chapter.relative_path);
                fs::copy(&chapter_source, &chapter_destination).map_err(|e| {
                    io::Error::new(
                        e.kind(),
                        format!(
                            "Failed to copy chapter from {} to {}: {}",
                            chapter_source.display(),
                            chapter.relative_path.display(),
                            e
                        ),
                    )
                })?;
                println!(
                    "Copied chapter from {} to {}",
                    chapter_source.display(),
                    chapter.relative_path.display()
                );
            }
        }
    }

    Ok(())
}

use std::{fs, path::PathBuf};

pub fn insert(media_source_path: &PathBuf, destination_path: &PathBuf) -> std::io::Result<()> {
    fs::copy(&media_source_path, destination_path)?;
    println!(
        "Copied movie from {} to {}",
        media_source_path.display(),
        destination_path.display()
    );
    Ok(())
}

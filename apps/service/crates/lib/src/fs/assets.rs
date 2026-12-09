use std::{fs, path::PathBuf};

use crate::structs::MediaAssets;

pub fn insert(assets: &[MediaAssets], storage_path: &PathBuf) -> std::io::Result<()> {
    for asset in assets {
        let destination = storage_path.join(&asset.relative_path);
        println!(
            "Copying asset from {} to {}",
            asset.source_path.display(),
            destination.display()
        );

        println!(
            "Creating directory {} for asset",
            destination.parent().unwrap().display()
        );
        fs::create_dir_all(destination.parent().unwrap())?;
        fs::copy(&asset.source_path, &destination)?;
    }

    Ok(())
}

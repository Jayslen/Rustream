use std::{fs, path::PathBuf};

use crate::structs::{AssetType, MediaAssets};

pub fn insert(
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

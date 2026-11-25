use clap::{Parser, ValueEnum};
use std::path::PathBuf;

use crate::types::media::MediaType;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(value_enum)]
    // Actions
    pub action: Actions,

    // Media type arg (movie or series)
    #[arg(value_enum)]
    pub media_type: MediaType,

    #[arg(short = 'i', long, help = "The IMDB ID of the media")]
    pub media_id: Option<String>,

    #[arg(short = 'c', long = "covers")]
    pub cover_img_dir: Option<PathBuf>,

    #[arg(short = 'p', long = "posters")]
    pub poster_img_dir: Option<PathBuf>,

    #[arg(short = 'm', long = "media")]
    pub media_path: Option<PathBuf>,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum Actions {
    Add,
    Mod,
    Del,
}

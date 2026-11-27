use crate::types::{
    BodyResponse,
    cli::Cli,
    media::{MediaAssets, MediaEntry},
};
use crate::{database, filesystem};
use dialoguer::Input;

pub mod helpers;

pub const STORAGE_PATH: &str = "/mnt/external-drive/streaming-service";

pub fn add(cli: &Cli) {
    let mut media_name = if let Some(media_id) = &cli.media_id {
        media_id.clone()
    } else {
        Input::new()
            .with_prompt("Enter the IMDB ID of the media \n")
            .interact_text()
            .unwrap()
    };

    let mut selected_media: Option<BodyResponse> = None;

    while match helpers::get_media_result(&media_name, false) {
        Ok(media_response) => {
            let confirm = true;
            if confirm {
                println!(
                    "Media confirmed: {} ({})",
                    media_response.title, media_response.year
                );
                selected_media = Some(media_response);
                false // Exit
            } else {
                media_name = Input::new()
                    .with_prompt("Enter the IMDB ID of the media")
                    .interact_text()
                    .unwrap();
                true // Continue
            }
        }
        Err(_) => {
            println!("Media not found.");
            media_name = Input::new()
                .with_prompt("Enter the IMDB ID of the media")
                .interact_text()
                .unwrap();
            true // Continue the loop
        }
    } {}

    let media_details = selected_media.expect("Media details should be available at this point");

    let covers_dir = helpers::get_path_value(&cli.cover_img_dir, "covers directory");
    let posters_dir = helpers::get_path_value(&cli.poster_img_dir, "posters directory");

    let media_path = helpers::get_path_value(&cli.media_path, "media file");
    //
    let media_entry = MediaEntry::new(
        cli.media_type,
        media_path,
        &media_details.title,
        &covers_dir,
        &posters_dir,
    );

    println!("{:#?}", media_details);

    filesystem::add_media(&media_entry).expect("Failed to add media to filesystem");

    database::add_media(&media_entry, &media_details)
        .map_err(|e| {
            eprintln!("Error adding media to database: {}", e);
            e
        })
        .expect("Failed to add media to database");
}

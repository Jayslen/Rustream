use dialoguer::{Confirm, Input};
use library::structs::BodyResponse;
use std::{fs, path::PathBuf};

pub fn get_path_value(path: &Option<PathBuf>, path_msg: &str) -> PathBuf {
    match path {
        Some(p) => p.clone(),
        None => loop {
            let input = Input::<String>::new()
                .with_prompt(format!("Enter the path to the {}", path_msg))
                .interact_text()
                .unwrap();

            match fs::exists(&input) {
                Ok(exists) => {
                    if exists {
                        return PathBuf::from(input);
                    } else {
                        println!("The path does not exist. Please try again.");
                    }
                }
                Err(e) => {
                    println!("Error checking the path: {}. Please try again.", e);
                }
            }
        },
    }
}

pub fn get_media_result(
    title: &String,
    test: bool,
) -> Result<BodyResponse, Box<dyn std::error::Error>> {
    let api_key = std::env::var("API_KEY")?;

    if test {
        return Ok(BodyResponse {
            title: "Avatar: The Last Airbender".to_string(),
            year: "2005–2008".to_string(),
            genre: "Animation, Action, Adventure".to_string(),
            director: "Lauren MacMullan, Giancarlo Volpe, Ethan Spaulding".to_string(),
            writer: "Michael Dante DiMartino, Bryan Konietzko, Aaron Ehasz".to_string(),
            actors: "Dee Bradley Baker, Zach Tyler Eisen, Mae Whitman, Jack De Sena".to_string(),
            plot: "Aang, a young boy and the last surviving Airbender, discovers he is the Avatar, the only person capable of mastering all four elements. Alongside his friends Katara, Sokka, and later Toph, he journeys across the world to master the elements and defeat the Fire Nation.".to_string(),
        });
    }

    let api = format!(
        "https://www.omdbapi.com/?{}={}&apikey={}",
        if title.starts_with("tt") { "i" } else { "t" },
        title,
        api_key
    );

    let res = ureq::get(api)
        .call()?
        .body_mut()
        .read_json::<BodyResponse>()?;

    Ok(res)
}

pub fn confirm_media(media_response: &BodyResponse) -> bool {
    let confirm = Confirm::new()
        .with_prompt(format!(
            "{} ({}) - Confirm?",
            media_response.title, media_response.year
        ))
        .default(true)
        .interact()
        .unwrap();

    confirm
}

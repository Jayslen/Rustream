use serde::Deserialize;

pub mod cli;
pub mod media;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct BodyResponse {
    pub title: String,
    pub year: String,
    // rated: String,
    // released: String,
    // runtime: String,
    pub genre: String,
    pub director: String,
    pub writer: String,
    pub actors: String,
    pub plot: String,
    // language: String,
    // country: String,
    // awards: String,
    // poster: String,
    // ratings: Vec<Rating>,
    // metascore: String,

    // #[serde(rename = "imdbRating")]
    // imdb_rating: String,

    // #[serde(rename = "imdbVotes")]
    // imdb_votes: String,

    // #[serde(rename = "imdbID")]
    // imdb_id: String,
    // #[serde(rename = "Type")]
    // media_type: String,

    // dvd: String,
    // box_office: String,
    // production: String,
    // website: String,
    // response: String,
}

// #[derive(Debug, Deserialize)]
// struct Rating {
//     #[serde(rename = "Source")]
//     source: String,
//
//     #[serde(rename = "Value")]
//     value: String,
// }

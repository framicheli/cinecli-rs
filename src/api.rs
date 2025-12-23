use reqwest::Client;
use serde::Deserialize;
use std::time::Duration;

const BASE_URL: &str = "https://yts.lt/api/v2";

#[derive(Debug, Clone, Deserialize)]
pub struct Torrent {
    pub url: String,
    pub hash: String,
    pub quality: String,
    pub seeds: u32,
}

#[derive(Debug, Deserialize)]
pub struct Movie {
    pub id: u32,
    pub title: String,
    pub year: Option<u16>,
    pub rating: Option<f32>,
    pub summary: Option<String>,
    #[serde(default)]
    pub torrents: Vec<Torrent>,
}

#[derive(Debug, Deserialize)]
struct MoviesResponse {
    data: Option<MoviesData>,
}

#[derive(Debug, Deserialize)]
struct MoviesData {
    movies: Option<Vec<Movie>>,
}

#[derive(Debug, Deserialize)]
struct MovieDetailsResponse {
    data: MovieDetailsData,
}

#[derive(Debug, Deserialize)]
struct MovieDetailsData {
    movie: Movie,
}

pub struct YtsClient {
    client: Client,
}

impl YtsClient {
    pub fn new_with_timeout(timeout: Duration) -> Self {
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .expect("Failed to build HTTP client");

        Self { client }
    }

    pub async fn search_movies(
        &self,
        query: &str,
        limit: u8,
    ) -> Result<Vec<Movie>, reqwest::Error> {
        let response = self
            .client
            .get(format!("{BASE_URL}/list_movies.json"))
            .query(&[("query_term", query), ("limit", &limit.to_string())])
            .send()
            .await?
            .error_for_status()?
            .json::<MoviesResponse>()
            .await?;

        Ok(response.data.and_then(|d| d.movies).unwrap_or_default())
    }

    pub async fn get_movie_details(&self, movie_id: u32) -> Result<Movie, reqwest::Error> {
        let response = self
            .client
            .get(format!("{BASE_URL}/movie_details.json"))
            .query(&[
                ("movie_id", &movie_id.to_string()),
                ("with_images", &"true".to_string()),
                ("with_cast", &"true".to_string()),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<MovieDetailsResponse>()
            .await?;

        Ok(response.data.movie)
    }
}

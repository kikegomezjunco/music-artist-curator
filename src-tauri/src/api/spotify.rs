use reqwest::Client;
use serde::Deserialize;
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};

#[derive(Debug, Clone)]
pub struct SpotifyArtistInfo {
    pub id: String,
    pub name: String,
    pub popularity: u32,
    pub followers: u32,
    pub image_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SpotifyTokenResponse {
    access_token: String,
    #[allow(dead_code)]
    token_type: String,
    #[allow(dead_code)]
    expires_in: u32,
}

#[derive(Debug, Deserialize)]
struct SpotifySearchResponse {
    artists: SpotifyArtistsContainer,
}

#[derive(Debug, Deserialize)]
struct SpotifyArtistsContainer {
    items: Vec<SpotifyArtist>,
}

#[derive(Debug, Deserialize)]
struct SpotifyArtist {
    id: String,
    name: String,
    popularity: u32,
    followers: SpotifyFollowers,
    images: Vec<SpotifyImage>,
}

#[derive(Debug, Deserialize)]
struct SpotifyFollowers {
    total: u32,
}

#[derive(Debug, Deserialize)]
struct SpotifyImage {
    url: String,
    #[allow(dead_code)]
    width: Option<u32>,
    #[allow(dead_code)]
    height: Option<u32>,
}

pub struct SpotifyClient {
    client: Client,
    client_id: String,
    client_secret: String,
    access_token: Option<String>,
}

impl SpotifyClient {
    pub fn new(client_id: String, client_secret: String) -> Self {
        Self {
            client: Client::new(),
            client_id,
            client_secret,
            access_token: None,
        }
    }

    async fn refresh_access_token(&mut self) -> Result<String, String> {
        // Get new token using client credentials flow
        let credentials = format!("{}:{}", self.client_id, self.client_secret);
        let encoded = BASE64.encode(credentials.as_bytes());

        let response = self.client
            .post("https://accounts.spotify.com/api/token")
            .header("Authorization", format!("Basic {}", encoded))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body("grant_type=client_credentials")
            .send()
            .await
            .map_err(|e| format!("Token request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Spotify auth failed ({}): {}", status, text));
        }

        let token_response: SpotifyTokenResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse token response: {}", e))?;

        self.access_token = Some(token_response.access_token.clone());
        Ok(token_response.access_token)
    }

    async fn get_access_token(&mut self) -> Result<String, String> {
        if let Some(ref token) = self.access_token {
            return Ok(token.clone());
        }
        self.refresh_access_token().await
    }

    pub async fn search_artist(&mut self, name: &str) -> Result<Option<SpotifyArtistInfo>, String> {
        // Try up to 2 times (initial + 1 retry after token refresh)
        for attempt in 0..2 {
            let token = self.get_access_token().await?;

            let url = format!(
                "https://api.spotify.com/v1/search?q={}&type=artist&limit=1",
                urlencoding::encode(name)
            );

            let response = self.client
                .get(&url)
                .header("Authorization", format!("Bearer {}", token))
                .send()
                .await
                .map_err(|e| format!("Search request failed: {}", e))?;

            if response.status() == 401 && attempt == 0 {
                // Token expired, refresh and retry
                self.access_token = None;
                continue;
            }

            if !response.status().is_success() {
                return Err(format!("Spotify API error: {}", response.status()));
            }

            let data: SpotifySearchResponse = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse response: {}", e))?;

            return Ok(data.artists.items.into_iter().next().map(|artist| {
                SpotifyArtistInfo {
                    id: artist.id,
                    name: artist.name,
                    popularity: artist.popularity,
                    followers: artist.followers.total,
                    image_url: artist.images.into_iter().next().map(|img| img.url),
                }
            }));
        }

        Err("Failed to search artist after retry".to_string())
    }

    /// Get top artists from Spotify (using search by popular genres)
    pub async fn get_top_artists(&mut self, limit: u32, offset: u32) -> Result<Vec<SpotifyArtistInfo>, String> {
        // Try up to 2 times (initial + 1 retry after token refresh)
        for attempt in 0..2 {
            let token = self.get_access_token().await?;

            // Spotify doesn't have a direct "top artists" endpoint for global charts
            // We'll search for artists in popular genres
            let genres = ["pop", "rock", "hip-hop", "r&b", "electronic", "country", "latin"];
            let genre = &genres[(offset as usize / 50) % genres.len()];

            let url = format!(
                "https://api.spotify.com/v1/search?q=genre:{}&type=artist&limit={}&offset={}",
                urlencoding::encode(genre),
                limit.min(50),
                offset % 50
            );

            let response = self.client
                .get(&url)
                .header("Authorization", format!("Bearer {}", token))
                .send()
                .await
                .map_err(|e| format!("Search request failed: {}", e))?;

            if response.status() == 401 && attempt == 0 {
                // Token expired, refresh and retry
                self.access_token = None;
                continue;
            }

            if !response.status().is_success() {
                return Err(format!("Spotify API error: {}", response.status()));
            }

            let data: SpotifySearchResponse = response
                .json()
                .await
                .map_err(|e| format!("Failed to parse response: {}", e))?;

            let mut artists: Vec<SpotifyArtistInfo> = data.artists.items
                .into_iter()
                .map(|artist| {
                    SpotifyArtistInfo {
                        id: artist.id,
                        name: artist.name,
                        popularity: artist.popularity,
                        followers: artist.followers.total,
                        image_url: artist.images.into_iter().next().map(|img| img.url),
                    }
                })
                .collect();

            // Sort by popularity
            artists.sort_by(|a, b| b.popularity.cmp(&a.popularity));

            return Ok(artists);
        }

        Err("Failed to get top artists after retry".to_string())
    }
}

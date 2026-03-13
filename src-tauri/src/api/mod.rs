pub mod unsplash;
pub mod pexels;
pub mod flickr;
pub mod wikimedia;
pub mod rate_limiter;
pub mod artist_seeding;
pub mod spotify;
pub mod musicbrainz_images;
pub mod google_images;
pub mod fanart_tv;
pub mod theaudiodb;
pub mod muzooka;
pub mod discogs;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub source: String,
    pub source_id: String,
    pub source_url: String,
    pub download_url: String,
    pub thumbnail_url: String,
    pub width: u32,
    pub height: u32,
    pub photographer_name: Option<String>,
    pub photographer_url: Option<String>,
    pub license_type: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchParams {
    pub query: String,
    pub min_width: u32,
    pub min_height: u32,
    pub orientation: Option<String>, // "landscape", "portrait", "square"
    pub per_page: u32,
    pub page: u32,
}

impl Default for SearchParams {
    fn default() -> Self {
        Self {
            query: String::new(),
            min_width: 1280, // HD minimum - relaxed for more results
            min_height: 720,
            orientation: None, // Don't filter by orientation - allow all
            per_page: 50, // Increased from 30 for more results
            page: 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiConfig {
    pub unsplash_access_key: Option<String>,
    pub pexels_api_key: Option<String>,
    pub flickr_api_key: Option<String>,
    pub google_api_key: Option<String>,
    pub google_search_engine_id: Option<String>,
    pub fanart_tv_api_key: Option<String>,
    pub muzooka_api_key: Option<String>,
    pub discogs_token: Option<String>,
}

impl ApiConfig {
    pub fn new() -> Self {
        Self {
            unsplash_access_key: None,
            pexels_api_key: None,
            flickr_api_key: None,
            google_api_key: None,
            google_search_engine_id: None,
            fanart_tv_api_key: None,
            muzooka_api_key: None,
            discogs_token: None,
        }
    }
}

use super::{SearchParams, SearchResult};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct PexelsSearchResponse {
    total_results: u32,
    page: u32,
    per_page: u32,
    photos: Vec<PexelsPhoto>,
}

#[derive(Debug, Deserialize)]
struct PexelsPhoto {
    id: u64,
    width: u32,
    height: u32,
    url: String,
    photographer: String,
    photographer_url: String,
    src: PexelsSrc,
    alt: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PexelsSrc {
    original: String,
    large2x: String,
    large: String,
    medium: String,
    small: String,
    portrait: String,
    landscape: String,
    tiny: String,
}

pub struct PexelsClient {
    client: Client,
    api_key: String,
}

impl PexelsClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }

    pub async fn search(&self, params: &SearchParams) -> Result<Vec<SearchResult>, String> {
        // Build URL - only add orientation if specified
        let url = if let Some(ref orientation) = params.orientation {
            format!(
                "https://api.pexels.com/v1/search?query={}&orientation={}&per_page={}&page={}",
                urlencoding::encode(&params.query),
                orientation,
                params.per_page.min(80),
                params.page
            )
        } else {
            format!(
                "https://api.pexels.com/v1/search?query={}&per_page={}&page={}",
                urlencoding::encode(&params.query),
                params.per_page.min(80),
                params.page
            )
        };

        let response = self.client
            .get(&url)
            .header("Authorization", &self.api_key)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Pexels API error {}: {}", status, text));
        }

        let search_response: PexelsSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let results: Vec<SearchResult> = search_response.photos
            .into_iter()
            .filter(|photo| {
                // At least one dimension should meet minimum (more lenient)
                photo.width >= params.min_width || photo.height >= params.min_height
            })
            .map(|photo| {
                SearchResult {
                    source: "pexels".to_string(),
                    source_id: photo.id.to_string(),
                    source_url: photo.url,
                    download_url: photo.src.original.clone(),
                    thumbnail_url: photo.src.medium,
                    width: photo.width,
                    height: photo.height,
                    photographer_name: Some(photo.photographer),
                    photographer_url: Some(photo.photographer_url),
                    license_type: "Pexels License".to_string(),
                    description: photo.alt,
                }
            })
            .collect();

        Ok(results)
    }

    /// Download an image to a local path
    pub async fn download_image(&self, url: &str, dest_path: &std::path::Path) -> Result<(), String> {
        let response = self.client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Download failed: {}", response.status()));
        }

        let bytes = response.bytes().await
            .map_err(|e| format!("Failed to read response: {}", e))?;

        // Ensure parent directory exists
        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        std::fs::write(dest_path, bytes)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }
}

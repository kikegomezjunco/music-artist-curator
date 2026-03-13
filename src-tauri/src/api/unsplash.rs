use super::{SearchParams, SearchResult};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct UnsplashSearchResponse {
    total: u32,
    total_pages: u32,
    results: Vec<UnsplashPhoto>,
}

#[derive(Debug, Deserialize)]
struct UnsplashPhoto {
    id: String,
    width: u32,
    height: u32,
    description: Option<String>,
    alt_description: Option<String>,
    urls: UnsplashUrls,
    links: UnsplashLinks,
    user: UnsplashUser,
}

#[derive(Debug, Deserialize)]
struct UnsplashUrls {
    raw: String,
    full: String,
    regular: String,
    small: String,
    thumb: String,
}

#[derive(Debug, Deserialize)]
struct UnsplashLinks {
    html: String,
    download: String,
    download_location: String,
}

#[derive(Debug, Deserialize)]
struct UnsplashUser {
    name: String,
    username: String,
    links: UnsplashUserLinks,
}

#[derive(Debug, Deserialize)]
struct UnsplashUserLinks {
    html: String,
}

pub struct UnsplashClient {
    client: Client,
    access_key: String,
}

impl UnsplashClient {
    pub fn new(access_key: String) -> Self {
        Self {
            client: Client::new(),
            access_key,
        }
    }

    pub async fn search(&self, params: &SearchParams) -> Result<Vec<SearchResult>, String> {
        let orientation = params.orientation.as_deref().unwrap_or("landscape");

        let url = format!(
            "https://api.unsplash.com/search/photos?query={}&orientation={}&per_page={}&page={}",
            urlencoding::encode(&params.query),
            orientation,
            params.per_page,
            params.page
        );

        let response = self.client
            .get(&url)
            .header("Authorization", format!("Client-ID {}", self.access_key))
            .header("Accept-Version", "v1")
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Unsplash API error {}: {}", status, text));
        }

        let search_response: UnsplashSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let results: Vec<SearchResult> = search_response.results
            .into_iter()
            .filter(|photo| {
                photo.width >= params.min_width && photo.height >= params.min_height
            })
            .map(|photo| {
                SearchResult {
                    source: "unsplash".to_string(),
                    source_id: photo.id.clone(),
                    source_url: photo.links.html.clone(),
                    download_url: format!("{}?w={}", photo.urls.raw, photo.width),
                    thumbnail_url: photo.urls.small.clone(),
                    width: photo.width,
                    height: photo.height,
                    photographer_name: Some(photo.user.name),
                    photographer_url: Some(photo.user.links.html),
                    license_type: "Unsplash License".to_string(),
                    description: photo.description.or(photo.alt_description),
                }
            })
            .collect();

        Ok(results)
    }

    /// Trigger a download event (required by Unsplash API guidelines)
    pub async fn track_download(&self, photo_id: &str) -> Result<String, String> {
        let url = format!(
            "https://api.unsplash.com/photos/{}/download",
            photo_id
        );

        let response = self.client
            .get(&url)
            .header("Authorization", format!("Client-ID {}", self.access_key))
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Failed to track download: {}", response.status()));
        }

        #[derive(Deserialize)]
        struct DownloadResponse {
            url: String,
        }

        let download_response: DownloadResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        Ok(download_response.url)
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

use super::SearchResult;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

const DISCOGS_API_BASE: &str = "https://api.discogs.com";

#[derive(Debug, Deserialize)]
struct DiscogsSearchResponse {
    pagination: Option<DiscogsPagination>,
    results: Vec<DiscogsSearchResult>,
}

#[derive(Debug, Deserialize)]
struct DiscogsPagination {
    items: Option<u32>,
    page: Option<u32>,
    pages: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct DiscogsSearchResult {
    id: u64,
    #[serde(rename = "type")]
    result_type: Option<String>,
    title: Option<String>,
    thumb: Option<String>,
    cover_image: Option<String>,
    resource_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DiscogsArtist {
    id: u64,
    name: String,
    #[serde(default)]
    images: Vec<DiscogsImage>,
    profile: Option<String>,
    uri: Option<String>,
    urls: Option<Vec<String>>,
    #[serde(default)]
    members: Vec<DiscogsMember>,
}

#[derive(Debug, Deserialize)]
struct DiscogsImage {
    #[serde(rename = "type")]
    image_type: Option<String>,
    uri: Option<String>,
    resource_url: Option<String>,
    uri150: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct DiscogsMember {
    id: Option<u64>,
    name: Option<String>,
    resource_url: Option<String>,
}

pub struct DiscogsClient {
    client: Client,
    token: String,
}

impl DiscogsClient {
    pub fn new(token: String) -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 +https://github.com/music-artist-curator")
                .build()
                .unwrap_or_else(|_| Client::new()),
            token,
        }
    }

    /// Search for artist images on Discogs
    pub async fn search_artist(&self, artist_name: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        // Search for the artist
        let search_url = format!(
            "{}/database/search?q={}&type=artist&per_page=10",
            DISCOGS_API_BASE,
            urlencoding::encode(artist_name)
        );

        let response = self.client
            .get(&search_url)
            .header("Authorization", format!("Discogs token={}", self.token))
            .send()
            .await
            .map_err(|e| format!("Discogs search failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            if status.as_u16() == 401 {
                return Err("Discogs token invalid. Get a Personal Access Token from https://www.discogs.com/settings/developers".to_string());
            }
            if status.as_u16() == 429 {
                return Err("Discogs rate limit exceeded. Please wait a moment.".to_string());
            }
            return Err(format!("Discogs API error: {}", status));
        }

        let search_response: DiscogsSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Discogs response: {}", e))?;

        if search_response.results.is_empty() {
            return Ok(vec![]);
        }

        let mut all_results: Vec<SearchResult> = Vec::new();
        let mut seen_urls: HashSet<String> = HashSet::new();

        // Get detailed info for top matching artists
        for search_result in search_response.results.iter().take(5) {
            // Only process artist results
            if search_result.result_type.as_deref() != Some("artist") {
                continue;
            }

            // Fetch full artist details including images
            if let Some(resource_url) = &search_result.resource_url {
                if let Ok(images) = self.fetch_artist_images(resource_url, per_page).await {
                    for result in images {
                        if !seen_urls.contains(&result.download_url) {
                            seen_urls.insert(result.download_url.clone());
                            all_results.push(result);
                        }

                        if all_results.len() >= per_page as usize {
                            break;
                        }
                    }
                }
            }

            // Also include cover image from search result if available
            if let Some(cover_url) = &search_result.cover_image {
                if !cover_url.is_empty() && !seen_urls.contains(cover_url) && !cover_url.contains("spacer.gif") {
                    seen_urls.insert(cover_url.clone());

                    all_results.push(SearchResult {
                        source: "discogs".to_string(),
                        source_id: format!("search-{}", search_result.id),
                        source_url: format!("https://www.discogs.com/artist/{}", search_result.id),
                        download_url: cover_url.clone(),
                        thumbnail_url: search_result.thumb.clone().unwrap_or_default(),
                        width: 600,  // Discogs cover images are typically this size
                        height: 600,
                        photographer_name: Some("Discogs Community".to_string()),
                        photographer_url: Some("https://www.discogs.com".to_string()),
                        license_type: "Discogs Community Database".to_string(),
                        description: search_result.title.clone(),
                    });
                }
            }

            // Rate limiting between requests
            tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

            if all_results.len() >= per_page as usize {
                break;
            }
        }

        // Sort by resolution (highest first)
        all_results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(all_results)
    }

    /// Fetch detailed artist images
    async fn fetch_artist_images(&self, resource_url: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let response = self.client
            .get(resource_url)
            .header("Authorization", format!("Discogs token={}", self.token))
            .send()
            .await
            .map_err(|e| format!("Discogs artist request failed: {}", e))?;

        if !response.status().is_success() {
            return Ok(vec![]);
        }

        let artist: DiscogsArtist = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse artist response: {}", e))?;

        let mut results: Vec<SearchResult> = Vec::new();

        // Process images - prioritize primary images
        let mut primary_images: Vec<&DiscogsImage> = vec![];
        let mut secondary_images: Vec<&DiscogsImage> = vec![];

        for image in &artist.images {
            if image.image_type.as_deref() == Some("primary") {
                primary_images.push(image);
            } else {
                secondary_images.push(image);
            }
        }

        // Process primary images first, then secondary
        for image in primary_images.iter().chain(secondary_images.iter()) {
            if results.len() >= per_page as usize {
                break;
            }

            if let Some(uri) = &image.uri {
                if uri.is_empty() || uri.contains("spacer.gif") {
                    continue;
                }

                let width = image.width.unwrap_or(600);
                let height = image.height.unwrap_or(600);

                // Discogs images are typically good quality
                let thumbnail_url = image.uri150.clone()
                    .unwrap_or_else(|| uri.clone());

                let image_type = image.image_type.clone().unwrap_or_else(|| "image".to_string());

                results.push(SearchResult {
                    source: "discogs".to_string(),
                    source_id: format!("{}-{}", artist.id, results.len()),
                    source_url: artist.uri.clone().unwrap_or_else(|| {
                        format!("https://www.discogs.com/artist/{}", artist.id)
                    }),
                    download_url: uri.clone(),
                    thumbnail_url,
                    width,
                    height,
                    photographer_name: Some("Discogs Community".to_string()),
                    photographer_url: Some("https://www.discogs.com".to_string()),
                    license_type: "Discogs Community Database".to_string(),
                    description: Some(format!("{} - {} Image", artist.name, image_type)),
                });
            }
        }

        Ok(results)
    }

    /// Search for releases by an artist to get album artwork
    pub async fn search_artist_releases(&self, artist_name: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        // Search for releases by this artist
        let search_url = format!(
            "{}/database/search?q={}&type=release&per_page={}",
            DISCOGS_API_BASE,
            urlencoding::encode(artist_name),
            per_page.min(50)
        );

        let response = self.client
            .get(&search_url)
            .header("Authorization", format!("Discogs token={}", self.token))
            .send()
            .await
            .map_err(|e| format!("Discogs release search failed: {}", e))?;

        if !response.status().is_success() {
            return Ok(vec![]);
        }

        let search_response: DiscogsSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse release response: {}", e))?;

        let mut results: Vec<SearchResult> = Vec::new();
        let mut seen_urls: HashSet<String> = HashSet::new();

        for result in search_response.results {
            if results.len() >= per_page as usize {
                break;
            }

            if let Some(cover_url) = &result.cover_image {
                if cover_url.is_empty() || seen_urls.contains(cover_url) || cover_url.contains("spacer.gif") {
                    continue;
                }
                seen_urls.insert(cover_url.clone());

                results.push(SearchResult {
                    source: "discogs".to_string(),
                    source_id: format!("release-{}", result.id),
                    source_url: format!("https://www.discogs.com/release/{}", result.id),
                    download_url: cover_url.clone(),
                    thumbnail_url: result.thumb.clone().unwrap_or_default(),
                    width: 600,
                    height: 600,
                    photographer_name: Some("Discogs Community".to_string()),
                    photographer_url: Some("https://www.discogs.com".to_string()),
                    license_type: "Discogs Community Database".to_string(),
                    description: result.title.clone(),
                });
            }
        }

        Ok(results)
    }

    /// Download an image to a local path
    pub async fn download_image(&self, url: &str, dest_path: &std::path::Path) -> Result<(), String> {
        let response = self.client
            .get(url)
            .header("Authorization", format!("Discogs token={}", self.token))
            .send()
            .await
            .map_err(|e| format!("Download failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Download failed with status: {}", response.status()));
        }

        let bytes = response.bytes().await
            .map_err(|e| format!("Failed to read response: {}", e))?;

        if let Some(parent) = dest_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        std::fs::write(dest_path, bytes)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        Ok(())
    }
}

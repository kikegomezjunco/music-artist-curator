use super::SearchResult;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

const MUZOOKA_API_BASE: &str = "https://devapi.muzooka.com/v2";

#[derive(Debug, Deserialize)]
struct MuzookaSearchResponse {
    data: Vec<MuzookaArtist>,
    #[serde(default)]
    pages: Option<MuzookaPages>,
}

#[derive(Debug, Deserialize)]
struct MuzookaPages {
    #[serde(default)]
    total: u32,
}

#[derive(Debug, Deserialize)]
struct MuzookaArtist {
    id: String,
    name: String,
    #[serde(default)]
    image: Vec<MuzookaImage>,
    #[serde(rename = "imageSource")]
    image_source: Option<String>,
    city: Option<String>,
    country: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MuzookaImage {
    width: Option<u32>,
    height: Option<u32>,
    ratio: Option<String>,
    name: Option<String>,
    url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MuzookaImagesResponse {
    data: Vec<MuzookaImageSet>,
}

#[derive(Debug, Deserialize)]
struct MuzookaImageSet {
    id: Option<String>,
    #[serde(default)]
    images: Vec<MuzookaImageVariant>,
    #[serde(rename = "uploadedAt")]
    uploaded_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MuzookaImageVariant {
    width: Option<u32>,
    height: Option<u32>,
    ratio: Option<String>,
    size: Option<String>,
    url: Option<String>,
}

pub struct MuzookaClient {
    client: Client,
    api_key: String,
}

impl MuzookaClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 (https://github.com/music-artist-curator)")
                .build()
                .unwrap_or_else(|_| Client::new()),
            api_key,
        }
    }

    /// Search for artist images on Muzooka
    pub async fn search_artist(&self, artist_name: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        // First, search for the artist
        let search_url = format!(
            "{}/artists?name={}&limit=5",
            MUZOOKA_API_BASE,
            urlencoding::encode(artist_name)
        );

        let response = self.client
            .get(&search_url)
            .header("X-api-key", &self.api_key)
            .send()
            .await
            .map_err(|e| format!("Muzooka search failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            if status.as_u16() == 401 || status.as_u16() == 403 {
                return Err("Muzooka API key invalid or not authorized".to_string());
            }
            return Err(format!("Muzooka API error: {}", status));
        }

        let search_response: MuzookaSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Muzooka response: {}", e))?;

        if search_response.data.is_empty() {
            return Ok(vec![]);
        }

        let mut all_results: Vec<SearchResult> = Vec::new();
        let mut seen_urls: HashSet<String> = HashSet::new();

        // Get images for each matching artist
        for artist in search_response.data.iter().take(3) {
            // Get detailed images for this artist
            let images_url = format!("{}/artists/{}/images", MUZOOKA_API_BASE, artist.id);

            if let Ok(images) = self.fetch_artist_images(&images_url, &artist.name, &artist.id, per_page).await {
                for result in images {
                    if !seen_urls.contains(&result.download_url) {
                        seen_urls.insert(result.download_url.clone());
                        all_results.push(result);
                    }
                }
            }

            // Also process inline images from search response
            for image in &artist.image {
                if let Some(url) = &image.url {
                    if seen_urls.contains(url) || all_results.len() >= per_page as usize {
                        continue;
                    }
                    seen_urls.insert(url.clone());

                    let width = image.width.unwrap_or(1920);
                    let height = image.height.unwrap_or(1080);

                    // Only include reasonable resolution images
                    if width >= 640 && height >= 480 {
                        all_results.push(SearchResult {
                            source: "muzooka".to_string(),
                            source_id: format!("{}-inline-{}", artist.id, all_results.len()),
                            source_url: format!("https://www.muzooka.com/artist/{}", artist.id),
                            download_url: url.clone(),
                            thumbnail_url: url.clone(), // Muzooka provides sized variants
                            width,
                            height,
                            photographer_name: artist.image_source.clone().or(Some("Muzooka".to_string())),
                            photographer_url: Some("https://www.muzooka.com".to_string()),
                            license_type: "Muzooka Artist License".to_string(),
                            description: Some(format!("{} - {} {}",
                                artist.name,
                                image.ratio.clone().unwrap_or_default(),
                                image.name.clone().unwrap_or_default()
                            )),
                        });
                    }
                }
            }

            // Rate limiting between artists
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        }

        // Sort by resolution (highest first)
        all_results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(all_results.into_iter().take(per_page as usize).collect())
    }

    /// Fetch detailed images for a specific artist
    async fn fetch_artist_images(
        &self,
        url: &str,
        artist_name: &str,
        artist_id: &str,
        per_page: u32,
    ) -> Result<Vec<SearchResult>, String> {
        let response = self.client
            .get(url)
            .header("X-api-key", &self.api_key)
            .send()
            .await
            .map_err(|e| format!("Muzooka images request failed: {}", e))?;

        if !response.status().is_success() {
            return Ok(vec![]);
        }

        let images_response: MuzookaImagesResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse images response: {}", e))?;

        let mut results: Vec<SearchResult> = Vec::new();

        // Preferred sizes in order (largest first for quality)
        let preferred_sizes = ["large2", "large1", "medium2", "medium1", "small2"];
        // Preferred ratios for music artist photos
        let preferred_ratios = ["16x9", "4x3", "1x1", "21x9"];

        for image_set in images_response.data {
            let set_id = image_set.id.clone().unwrap_or_default();

            // Group images by ratio and find best size for each
            for ratio in &preferred_ratios {
                // Find the best (largest) image for this ratio
                let mut best_image: Option<&MuzookaImageVariant> = None;
                let mut best_size_index = usize::MAX;

                for image in &image_set.images {
                    if let Some(img_ratio) = &image.ratio {
                        if img_ratio == *ratio {
                            if let Some(size) = &image.size {
                                if let Some(idx) = preferred_sizes.iter().position(|&s| s == size) {
                                    if idx < best_size_index {
                                        best_size_index = idx;
                                        best_image = Some(image);
                                    }
                                }
                            }
                        }
                    }
                }

                if let Some(image) = best_image {
                    if let Some(url) = &image.url {
                        let width = image.width.unwrap_or(1920);
                        let height = image.height.unwrap_or(1080);

                        // Only include HD+ images
                        if width >= 1280 || height >= 720 {
                            results.push(SearchResult {
                                source: "muzooka".to_string(),
                                source_id: format!("{}-{}-{}", set_id, ratio, image.size.clone().unwrap_or_default()),
                                source_url: format!("https://www.muzooka.com/artist/{}", artist_id),
                                download_url: url.clone(),
                                thumbnail_url: self.get_thumbnail_url(&image_set.images, ratio),
                                width,
                                height,
                                photographer_name: Some("Muzooka".to_string()),
                                photographer_url: Some("https://www.muzooka.com".to_string()),
                                license_type: "Muzooka Artist License".to_string(),
                                description: Some(format!("{} - {} {}",
                                    artist_name,
                                    ratio,
                                    image.size.clone().unwrap_or_default()
                                )),
                            });

                            if results.len() >= per_page as usize {
                                return Ok(results);
                            }
                        }
                    }
                }
            }
        }

        Ok(results)
    }

    /// Get a thumbnail URL from an image set
    fn get_thumbnail_url(&self, images: &[MuzookaImageVariant], ratio: &str) -> String {
        // Try to find a small version of the same ratio
        for image in images {
            if let (Some(img_ratio), Some(size), Some(url)) = (&image.ratio, &image.size, &image.url) {
                if img_ratio == ratio && (size == "small1" || size == "small2") {
                    return url.clone();
                }
            }
        }
        // Fallback to any small image
        for image in images {
            if let (Some(size), Some(url)) = (&image.size, &image.url) {
                if size == "small1" || size == "small2" {
                    return url.clone();
                }
            }
        }
        // Last resort: return empty
        String::new()
    }

    /// Download an image to a local path
    pub async fn download_image(&self, url: &str, dest_path: &std::path::Path) -> Result<(), String> {
        let response = self.client
            .get(url)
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

use super::{SearchParams, SearchResult};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
struct FlickrSearchResponse {
    photos: FlickrPhotosContainer,
    stat: String,
}

#[derive(Debug, Deserialize)]
struct FlickrPhotosContainer {
    page: u32,
    pages: u32,
    perpage: u32,
    total: u32,
    photo: Vec<FlickrPhoto>,
}

#[derive(Debug, Deserialize)]
struct FlickrPhoto {
    id: String,
    owner: String,
    secret: String,
    server: String,
    farm: u32,
    title: String,
    ispublic: u8,
    isfriend: u8,
    isfamily: u8,
    // Extended info from extras
    url_o: Option<String>,
    width_o: Option<String>,
    height_o: Option<String>,
    url_l: Option<String>,
    width_l: Option<String>,
    height_l: Option<String>,
    url_k: Option<String>,
    width_k: Option<String>,
    height_k: Option<String>,
    url_c: Option<String>,
    url_z: Option<String>,
    ownername: Option<String>,
    license: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FlickrLicense {
    id: u32,
    name: String,
    url: String,
}

#[derive(Debug, Deserialize)]
struct FlickrLicensesResponse {
    licenses: FlickrLicensesContainer,
}

#[derive(Debug, Deserialize)]
struct FlickrLicensesContainer {
    license: Vec<FlickrLicense>,
}

/// Known Flickr group IDs for concert and live music photography
const CONCERT_PHOTO_GROUPS: &[&str] = &[
    "52240257802@N01", // Concert Photos
    "37718586@N00",    // Live Music Photography
    "44124364172@N01", // Concerts & Music
    "51035612836@N01", // Music Photography
    "78469498@N00",    // Festival Photography
];

pub struct FlickrClient {
    client: Client,
    api_key: String,
}

impl FlickrClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }

    /// Search for Creative Commons licensed images
    pub async fn search(&self, params: &SearchParams) -> Result<Vec<SearchResult>, String> {
        // License IDs for Creative Commons (allowing commercial use):
        // 4 = CC BY 2.0
        // 5 = CC BY-SA 2.0
        // 9 = CC0 (Public Domain)
        // 10 = Public Domain Mark
        let cc_licenses = "4,5,9,10";

        let url = format!(
            "https://www.flickr.com/services/rest/?method=flickr.photos.search\
            &api_key={}&text={}&license={}&sort=relevance\
            &extras=url_o,url_l,url_k,url_c,url_z,owner_name,license\
            &per_page={}&page={}&format=json&nojsoncallback=1",
            self.api_key,
            urlencoding::encode(&params.query),
            cc_licenses,
            params.per_page.min(500), // Flickr max is 500
            params.page
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Flickr API error {}: {}", status, text));
        }

        let search_response: FlickrSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        if search_response.stat != "ok" {
            return Err("Flickr API returned error status".to_string());
        }

        let results: Vec<SearchResult> = search_response.photos.photo
            .into_iter()
            .filter_map(|photo| self.process_photo(photo, params.min_width, params.min_height, false))
            .collect();

        Ok(results)
    }

    /// Enhanced search optimized for music artists
    /// Searches with multiple query variations, tags, and in concert photography groups
    pub async fn search_music_artist(&self, artist_name: &str, min_width: u32, min_height: u32, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let mut all_results: Vec<SearchResult> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();

        let cc_licenses = "4,5,9,10";

        // Expanded music-related tags for better coverage
        let music_tags = vec!["concert", "live", "gig", "festival", "performance", "music", "stage", "tour", "show", "band"];

        // Search with artist name + music tags
        for tag in &music_tags {
            let url = format!(
                "https://www.flickr.com/services/rest/?method=flickr.photos.search\
                &api_key={}&text={}&tags={}&license={}&sort=interestingness-desc\
                &extras=url_o,url_l,url_k,url_c,url_z,owner_name,license\
                &per_page={}&page=1&format=json&nojsoncallback=1",
                self.api_key,
                urlencoding::encode(artist_name),
                tag,
                cc_licenses,
                (per_page / music_tags.len() as u32).max(10).min(100)
            );

            if let Ok(results) = self.execute_search(&url, min_width, min_height, true).await {
                for result in results {
                    if !seen_ids.contains(&result.source_id) {
                        seen_ids.insert(result.source_id.clone());
                        all_results.push(result);
                    }
                }
            }

            // Rate limiting
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        // Search in concert photography groups
        for group_id in CONCERT_PHOTO_GROUPS {
            let url = format!(
                "https://www.flickr.com/services/rest/?method=flickr.photos.search\
                &api_key={}&text={}&group_id={}&license={}&sort=relevance\
                &extras=url_o,url_l,url_k,url_c,url_z,owner_name,license\
                &per_page=30&page=1&format=json&nojsoncallback=1",
                self.api_key,
                urlencoding::encode(artist_name),
                group_id,
                cc_licenses
            );

            if let Ok(results) = self.execute_search(&url, min_width, min_height, true).await {
                for result in results {
                    if !seen_ids.contains(&result.source_id) {
                        seen_ids.insert(result.source_id.clone());
                        all_results.push(result);
                    }
                }
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        // Also do a regular search sorted by interestingness
        let url = format!(
            "https://www.flickr.com/services/rest/?method=flickr.photos.search\
            &api_key={}&text={}&license={}&sort=interestingness-desc\
            &extras=url_o,url_l,url_k,url_c,url_z,owner_name,license\
            &per_page={}&page=1&format=json&nojsoncallback=1",
            self.api_key,
            urlencoding::encode(artist_name),
            cc_licenses,
            per_page.min(100)
        );

        if let Ok(results) = self.execute_search(&url, min_width, min_height, true).await {
            for result in results {
                if !seen_ids.contains(&result.source_id) {
                    seen_ids.insert(result.source_id.clone());
                    all_results.push(result);
                }
            }
        }

        // Sort by resolution (highest first)
        all_results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(all_results)
    }

    /// Execute a search request and parse results
    async fn execute_search(&self, url: &str, min_width: u32, min_height: u32, strict: bool) -> Result<Vec<SearchResult>, String> {
        let response = self.client
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Flickr API error: {}", response.status()));
        }

        let search_response: FlickrSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        if search_response.stat != "ok" {
            return Err("Flickr API returned error status".to_string());
        }

        let results: Vec<SearchResult> = search_response.photos.photo
            .into_iter()
            .filter_map(|photo| self.process_photo(photo, min_width, min_height, strict))
            .collect();

        Ok(results)
    }

    /// Process a photo and apply filters
    fn process_photo(&self, photo: FlickrPhoto, min_width: u32, min_height: u32, strict: bool) -> Option<SearchResult> {
        // Try to get the original URL, fall back to large k (2048px), then large
        let (download_url, width, height) = if let (Some(url), Some(w), Some(h)) =
            (&photo.url_o, &photo.width_o, &photo.height_o) {
            (url.clone(), w.parse().unwrap_or(0), h.parse().unwrap_or(0))
        } else if let (Some(url), Some(w), Some(h)) =
            (&photo.url_k, &photo.width_k, &photo.height_k) {
            (url.clone(), w.parse().unwrap_or(0), h.parse().unwrap_or(0))
        } else if let (Some(url), Some(w), Some(h)) =
            (&photo.url_l, &photo.width_l, &photo.height_l) {
            (url.clone(), w.parse().unwrap_or(0), h.parse().unwrap_or(0))
        } else {
            return None;
        };

        if strict {
            // Relaxed strict mode: 1280x720 minimum (HD), allows square or landscape
            let actual_min_width = min_width.max(1280);
            let actual_min_height = min_height.max(720);

            if width < actual_min_width || height < actual_min_height {
                return None;
            }

            // Allow square or landscape (aspect ratio >= 1.0)
            let aspect_ratio = width as f64 / height as f64;
            if aspect_ratio < 1.0 {
                return None;
            }
        } else {
            // Standard mode: at least one dimension should meet minimum
            if width < min_width && height < min_height {
                return None;
            }
        }

        let thumbnail_url = photo.url_z
            .or(photo.url_c.clone())
            .unwrap_or_else(|| {
                format!(
                    "https://live.staticflickr.com/{}/{}_{}_z.jpg",
                    photo.server, photo.id, photo.secret
                )
            });

        let license_type = match photo.license.as_deref() {
            Some("4") => "CC BY 2.0",
            Some("5") => "CC BY-SA 2.0",
            Some("9") => "CC0 Public Domain",
            Some("10") => "Public Domain Mark",
            _ => "Creative Commons",
        };

        Some(SearchResult {
            source: "flickr".to_string(),
            source_id: photo.id.clone(),
            source_url: format!("https://www.flickr.com/photos/{}/{}", photo.owner, photo.id),
            download_url,
            thumbnail_url,
            width,
            height,
            photographer_name: photo.ownername,
            photographer_url: Some(format!("https://www.flickr.com/people/{}", photo.owner)),
            license_type: license_type.to_string(),
            description: Some(photo.title),
        })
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

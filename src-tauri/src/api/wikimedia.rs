use super::{SearchParams, SearchResult};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
struct WikimediaSearchResponse {
    query: Option<WikimediaQuery>,
}

#[derive(Debug, Deserialize)]
struct WikimediaQuery {
    pages: Option<std::collections::HashMap<String, WikimediaPage>>,
    #[serde(default)]
    categorymembers: Vec<WikimediaCategoryMember>,
}

#[derive(Debug, Deserialize)]
struct WikimediaCategoryMember {
    pageid: Option<i64>,
    title: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WikimediaPage {
    pageid: Option<i64>,
    title: Option<String>,
    imageinfo: Option<Vec<WikimediaImageInfo>>,
}

#[derive(Debug, Deserialize)]
struct WikimediaImageInfo {
    url: Option<String>,
    descriptionurl: Option<String>,
    width: Option<u32>,
    height: Option<u32>,
    size: Option<u64>,
    user: Option<String>,
    extmetadata: Option<WikimediaExtMetadata>,
    thumburl: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WikimediaExtMetadata {
    #[serde(rename = "LicenseShortName")]
    license_short_name: Option<WikimediaMetadataValue>,
    #[serde(rename = "Artist")]
    artist: Option<WikimediaMetadataValue>,
    #[serde(rename = "ImageDescription")]
    image_description: Option<WikimediaMetadataValue>,
}

#[derive(Debug, Deserialize)]
struct WikimediaMetadataValue {
    value: Option<String>,
}

/// Search parameters optimized for music artist images
pub struct MusicArtistSearchParams {
    pub artist_name: String,
    pub min_width: u32,
    pub min_height: u32,
    pub per_page: u32,
}

pub struct WikimediaClient {
    client: Client,
}

impl WikimediaClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 (https://github.com/your-repo; your@email.com)")
                .build()
                .unwrap_or_else(|_| Client::new()),
        }
    }

    /// Search for images on Wikimedia Commons
    pub async fn search(&self, params: &SearchParams) -> Result<Vec<SearchResult>, String> {
        // First, search for files
        let search_url = format!(
            "https://commons.wikimedia.org/w/api.php?action=query\
            &generator=search&gsrsearch={} filetype:bitmap\
            &gsrnamespace=6&gsrlimit={}\
            &prop=imageinfo&iiprop=url|size|user|extmetadata\
            &iiurlwidth=640&format=json",
            urlencoding::encode(&params.query),
            params.per_page.min(50) // Wikimedia max is 50 for generators
        );

        let response = self.client
            .get(&search_url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Wikimedia API error {}: {}", status, text));
        }

        let search_response: WikimediaSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let pages = match search_response.query {
            Some(query) => query.pages.unwrap_or_default(),
            None => return Ok(vec![]),
        };

        let results: Vec<SearchResult> = pages
            .into_values()
            .filter_map(|page| {
                self.process_page(page, params.min_width, params.min_height, params.orientation.as_deref())
            })
            .collect();

        Ok(results)
    }

    /// Enhanced search optimized for music artists
    /// Searches with multiple query variations and keywords for better results
    pub async fn search_music_artist(&self, artist_name: &str, min_width: u32, min_height: u32, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let mut all_results: Vec<SearchResult> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();

        // Search queries optimized for music artists - expanded for more results
        let search_queries = vec![
            format!("{} concert", artist_name),
            format!("{} live", artist_name),
            format!("{} performing", artist_name),
            format!("{} musician", artist_name),
            format!("{} singer", artist_name),
            format!("{} band", artist_name),
            format!("{} stage", artist_name),
            format!("{} tour", artist_name),
            format!("{} festival", artist_name),
            artist_name.to_string(),
        ];

        // Increased results per query to get more total results
        let results_per_query = (per_page / search_queries.len() as u32).max(15);

        for query in search_queries {
            let search_url = format!(
                "https://commons.wikimedia.org/w/api.php?action=query\
                &generator=search&gsrsearch={} filetype:bitmap\
                &gsrnamespace=6&gsrlimit={}\
                &prop=imageinfo&iiprop=url|size|user|extmetadata\
                &iiurlwidth=640&format=json",
                urlencoding::encode(&query),
                results_per_query.min(50)
            );

            if let Ok(response) = self.client.get(&search_url).send().await {
                if response.status().is_success() {
                    if let Ok(search_response) = response.json::<WikimediaSearchResponse>().await {
                        if let Some(query_data) = search_response.query {
                            if let Some(pages) = query_data.pages {
                                for page in pages.into_values() {
                                    if let Some(result) = self.process_page_strict(page, min_width, min_height) {
                                        if !seen_ids.contains(&result.source_id) {
                                            seen_ids.insert(result.source_id.clone());
                                            all_results.push(result);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Rate limiting between queries
            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        // Also search in music-related categories
        let category_results = self.search_music_categories(artist_name, min_width, min_height).await?;
        for result in category_results {
            if !seen_ids.contains(&result.source_id) {
                seen_ids.insert(result.source_id.clone());
                all_results.push(result);
            }
        }

        // Sort by resolution (highest first)
        all_results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(all_results)
    }

    /// Search in music-related categories on Wikimedia Commons
    async fn search_music_categories(&self, artist_name: &str, min_width: u32, min_height: u32) -> Result<Vec<SearchResult>, String> {
        let mut results: Vec<SearchResult> = Vec::new();

        // Try to find artist-specific category
        let category_searches = vec![
            format!("Category:{}", artist_name.replace(" ", "_")),
            format!("Category:{} (band)", artist_name.replace(" ", "_")),
            format!("Category:{} (musician)", artist_name.replace(" ", "_")),
            format!("Category:{} (singer)", artist_name.replace(" ", "_")),
        ];

        for category in category_searches {
            // Get images from category
            let cat_url = format!(
                "https://commons.wikimedia.org/w/api.php?action=query\
                &list=categorymembers&cmtitle={}\
                &cmtype=file&cmlimit=50&format=json",
                urlencoding::encode(&category)
            );

            if let Ok(response) = self.client.get(&cat_url).send().await {
                if response.status().is_success() {
                    if let Ok(cat_response) = response.json::<WikimediaSearchResponse>().await {
                        if let Some(query) = cat_response.query {
                            let titles: Vec<String> = query.categorymembers
                                .iter()
                                .filter_map(|m| m.title.clone())
                                .collect();

                            if !titles.is_empty() {
                                // Fetch image info for these files
                                let image_results = self.fetch_image_info(&titles, min_width, min_height).await?;
                                results.extend(image_results);
                            }
                        }
                    }
                }
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        Ok(results)
    }

    /// Fetch detailed image info for a list of file titles
    async fn fetch_image_info(&self, titles: &[String], min_width: u32, min_height: u32) -> Result<Vec<SearchResult>, String> {
        let mut results: Vec<SearchResult> = Vec::new();

        // Process in batches of 50 (API limit)
        for chunk in titles.chunks(50) {
            let titles_param = chunk.join("|");
            let info_url = format!(
                "https://commons.wikimedia.org/w/api.php?action=query\
                &titles={}\
                &prop=imageinfo&iiprop=url|size|user|extmetadata\
                &iiurlwidth=640&format=json",
                urlencoding::encode(&titles_param)
            );

            if let Ok(response) = self.client.get(&info_url).send().await {
                if response.status().is_success() {
                    if let Ok(search_response) = response.json::<WikimediaSearchResponse>().await {
                        if let Some(query) = search_response.query {
                            if let Some(pages) = query.pages {
                                for page in pages.into_values() {
                                    if let Some(result) = self.process_page_strict(page, min_width, min_height) {
                                        results.push(result);
                                    }
                                }
                            }
                        }
                    }
                }
            }

            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
        }

        Ok(results)
    }

    /// Process a page with standard filtering
    fn process_page(&self, page: WikimediaPage, min_width: u32, min_height: u32, orientation: Option<&str>) -> Option<SearchResult> {
        let imageinfo = page.imageinfo?.into_iter().next()?;
        let width = imageinfo.width?;
        let height = imageinfo.height?;

        // Filter by minimum resolution
        if width < min_width || height < min_height {
            return None;
        }

        // Filter for landscape orientation if required
        if orientation == Some("landscape") && width <= height {
            return None;
        }

        self.create_search_result(page.pageid, page.title, imageinfo, width, height)
    }

    /// Process a page with relaxed filtering for music artist search
    /// Requires 1280x720 minimum, allows any aspect ratio >= 1.0
    fn process_page_strict(&self, page: WikimediaPage, min_width: u32, min_height: u32) -> Option<SearchResult> {
        let imageinfo = page.imageinfo?.into_iter().next()?;
        let width = imageinfo.width?;
        let height = imageinfo.height?;

        // Resolution requirements: 1280x720 minimum (HD) - relaxed from 1920x1080
        let actual_min_width = min_width.max(1280);
        let actual_min_height = min_height.max(720);

        if width < actual_min_width || height < actual_min_height {
            return None;
        }

        // Allow any aspect ratio >= 1.0 (square or landscape)
        // Removed strict landscape-only requirement
        let aspect_ratio = width as f64 / height as f64;
        if aspect_ratio < 1.0 {
            return None;
        }

        self.create_search_result(page.pageid, page.title, imageinfo, width, height)
    }

    /// Create a SearchResult from page data
    fn create_search_result(&self, pageid: Option<i64>, title: Option<String>, imageinfo: WikimediaImageInfo, width: u32, height: u32) -> Option<SearchResult> {
        let license = imageinfo.extmetadata.as_ref()
            .and_then(|m| m.license_short_name.as_ref())
            .and_then(|l| l.value.clone())
            .unwrap_or_else(|| "Unknown".to_string());

        // Only allow certain licenses
        let allowed_licenses = ["CC0", "CC BY", "CC BY-SA", "Public domain", "PD"];
        if !allowed_licenses.iter().any(|l| license.contains(l)) {
            return None;
        }

        let artist = imageinfo.extmetadata.as_ref()
            .and_then(|m| m.artist.as_ref())
            .and_then(|a| a.value.clone())
            .map(|a| {
                // Strip HTML tags from artist name
                let re = regex::Regex::new(r"<[^>]*>").ok();
                re.map(|r| r.replace_all(&a, "").to_string()).unwrap_or(a)
            });

        let description = imageinfo.extmetadata.as_ref()
            .and_then(|m| m.image_description.as_ref())
            .and_then(|d| d.value.clone())
            .map(|d| {
                // Strip HTML tags
                let re = regex::Regex::new(r"<[^>]*>").ok();
                re.map(|r| r.replace_all(&d, "").to_string()).unwrap_or(d)
            });

        let title = title.unwrap_or_default();
        let source_id = title.replace("File:", "");

        Some(SearchResult {
            source: "wikimedia".to_string(),
            source_id,
            source_url: imageinfo.descriptionurl.unwrap_or_else(|| {
                format!("https://commons.wikimedia.org/wiki/File:{}", urlencoding::encode(&title))
            }),
            download_url: imageinfo.url?,
            thumbnail_url: imageinfo.thumburl.unwrap_or_default(),
            width,
            height,
            photographer_name: artist.or(imageinfo.user),
            photographer_url: None,
            license_type: license,
            description,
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

impl Default for WikimediaClient {
    fn default() -> Self {
        Self::new()
    }
}

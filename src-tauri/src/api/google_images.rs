use super::{SearchParams, SearchResult};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

/// Google Custom Search API response
#[derive(Debug, Deserialize)]
struct GoogleSearchResponse {
    items: Option<Vec<GoogleSearchItem>>,
    #[serde(rename = "searchInformation")]
    search_information: Option<GoogleSearchInfo>,
}

#[derive(Debug, Deserialize)]
struct GoogleSearchInfo {
    #[serde(rename = "totalResults")]
    total_results: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GoogleSearchItem {
    title: Option<String>,
    link: String,
    #[serde(rename = "displayLink")]
    display_link: Option<String>,
    snippet: Option<String>,
    image: Option<GoogleImageInfo>,
}

#[derive(Debug, Deserialize)]
struct GoogleImageInfo {
    #[serde(rename = "contextLink")]
    context_link: Option<String>,
    height: Option<u32>,
    width: Option<u32>,
    #[serde(rename = "thumbnailLink")]
    thumbnail_link: Option<String>,
    #[serde(rename = "thumbnailHeight")]
    thumbnail_height: Option<u32>,
    #[serde(rename = "thumbnailWidth")]
    thumbnail_width: Option<u32>,
}

/// Google Custom Search client for finding Creative Commons images
pub struct GoogleImagesClient {
    client: Client,
    api_key: String,
    search_engine_id: String,
}

impl GoogleImagesClient {
    pub fn new(api_key: String, search_engine_id: String) -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0")
                .build()
                .unwrap_or_else(|_| Client::new()),
            api_key,
            search_engine_id,
        }
    }

    /// Search for Creative Commons licensed images using Google Custom Search API
    /// Uses the rights parameter to filter for CC licensed images
    pub async fn search(&self, params: &SearchParams) -> Result<Vec<SearchResult>, String> {
        let results = self.search_with_rights(&params.query, params.per_page, 1).await?;

        // Apply resolution and orientation filters
        let filtered: Vec<SearchResult> = results
            .into_iter()
            .filter(|r| {
                // Check minimum resolution
                if r.width < params.min_width || r.height < params.min_height {
                    return false;
                }
                // Check orientation if specified
                if params.orientation.as_deref() == Some("landscape") && r.width <= r.height {
                    return false;
                }
                true
            })
            .collect();

        Ok(filtered)
    }

    /// Enhanced search optimized for music artists
    /// Uses multiple search queries with concert/live keywords
    pub async fn search_music_artist(&self, artist_name: &str, min_width: u32, min_height: u32, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let mut all_results: Vec<SearchResult> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();

        // Search queries optimized for high-resolution concert photos
        let search_queries = vec![
            format!("{} concert high resolution", artist_name),
            format!("{} live performance", artist_name),
            format!("{} band photo", artist_name),
            format!("{} festival", artist_name),
            format!("{} musician", artist_name),
        ];

        // Distribute per_page across queries
        let results_per_query = (per_page / search_queries.len() as u32).max(5);

        for query in search_queries {
            match self.search_with_rights(&query, results_per_query, 1).await {
                Ok(results) => {
                    for result in results {
                        // Apply filters: 1920x1080 min, landscape, aspect ratio > 1.2
                        let actual_min_width = min_width.max(1920);
                        let actual_min_height = min_height.max(1080);

                        if result.width < actual_min_width || result.height < actual_min_height {
                            continue;
                        }

                        // Must be landscape
                        if result.width <= result.height {
                            continue;
                        }

                        // Aspect ratio > 1.2
                        let aspect_ratio = result.width as f64 / result.height as f64;
                        if aspect_ratio <= 1.2 {
                            continue;
                        }

                        if !seen_ids.contains(&result.source_id) {
                            seen_ids.insert(result.source_id.clone());
                            all_results.push(result);
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Google search query failed: {}", e);
                }
            }

            // Rate limiting - Google CSE has 100 queries/day free tier limit
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        }

        // Sort by resolution (highest first)
        all_results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(all_results)
    }

    /// Execute search with Creative Commons rights filter
    async fn search_with_rights(&self, query: &str, num: u32, start: u32) -> Result<Vec<SearchResult>, String> {
        // Google Custom Search API parameters:
        // - rights: Filter by usage rights
        //   - cc_publicdomain: Public Domain
        //   - cc_attribute: Creative Commons Attribution
        //   - cc_sharealike: Creative Commons ShareAlike
        //   - cc_noncommercial: Creative Commons NonCommercial (we exclude this)
        //   - cc_nonderived: Creative Commons NoDerivatives (we exclude this)
        // - searchType: image
        // - imgSize: huge, xlarge, large (we want high resolution)
        // - imgType: photo (exclude clipart, drawings, etc.)

        let url = format!(
            "https://www.googleapis.com/customsearch/v1\
            ?key={}\
            &cx={}\
            &q={}\
            &searchType=image\
            &rights=cc_publicdomain,cc_attribute,cc_sharealike\
            &imgSize=xlarge\
            &imgType=photo\
            &num={}\
            &start={}",
            self.api_key,
            self.search_engine_id,
            urlencoding::encode(query),
            num.min(10), // Google CSE max is 10 per request
            start
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Google API request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();

            // Check for quota exceeded
            if status.as_u16() == 429 || text.contains("quotaExceeded") {
                return Err("Google Custom Search API quota exceeded. Free tier allows 100 queries/day.".to_string());
            }

            return Err(format!("Google API error {}: {}", status, text));
        }

        let search_response: GoogleSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Google response: {}", e))?;

        let items = search_response.items.unwrap_or_default();

        let results: Vec<SearchResult> = items
            .into_iter()
            .filter_map(|item| {
                let image = item.image?;
                let width = image.width.unwrap_or(0);
                let height = image.height.unwrap_or(0);

                // Skip if dimensions are unknown or too small
                if width == 0 || height == 0 {
                    return None;
                }

                // Generate a unique source ID from the URL
                let source_id = format!("google-{}",
                    item.link.chars()
                        .filter(|c| c.is_alphanumeric())
                        .take(32)
                        .collect::<String>()
                );

                let thumbnail_url = image.thumbnail_link
                    .unwrap_or_else(|| item.link.clone());

                // Determine license type based on the rights filter
                // Since we filtered for CC licenses, we can assume they're CC licensed
                // but we should note that verification is recommended
                let license_type = "Creative Commons (verify at source)".to_string();

                Some(SearchResult {
                    source: "google".to_string(),
                    source_id,
                    source_url: image.context_link.unwrap_or_else(|| item.link.clone()),
                    download_url: item.link,
                    thumbnail_url,
                    width,
                    height,
                    photographer_name: item.display_link,
                    photographer_url: None,
                    license_type,
                    description: item.snippet,
                })
            })
            .collect();

        Ok(results)
    }

    /// Check if API credentials are valid by making a test request
    pub async fn validate_credentials(&self) -> Result<bool, String> {
        let url = format!(
            "https://www.googleapis.com/customsearch/v1\
            ?key={}\
            &cx={}\
            &q=test\
            &num=1",
            self.api_key,
            self.search_engine_id
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        match response.status().as_u16() {
            200 => Ok(true),
            400 => Err("Invalid Search Engine ID (cx parameter)".to_string()),
            403 => Err("Invalid API key or API not enabled in Google Cloud Console".to_string()),
            429 => Err("Daily quota exceeded (100 free queries/day)".to_string()),
            _ => Err(format!("Unexpected status: {}", response.status())),
        }
    }
}

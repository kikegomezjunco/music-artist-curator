use super::SearchResult;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

const TADB_API_BASE: &str = "https://www.theaudiodb.com/api/v1/json/2"; // Free tier API key

#[derive(Debug, Deserialize)]
struct TADBSearchResponse {
    artists: Option<Vec<TADBArtist>>,
}

#[derive(Debug, Deserialize)]
struct TADBArtist {
    #[serde(rename = "idArtist")]
    id_artist: Option<String>,
    #[serde(rename = "strArtist")]
    str_artist: Option<String>,
    #[serde(rename = "strArtistThumb")]
    str_artist_thumb: Option<String>,
    #[serde(rename = "strArtistLogo")]
    str_artist_logo: Option<String>,
    #[serde(rename = "strArtistCutout")]
    str_artist_cutout: Option<String>,
    #[serde(rename = "strArtistClearart")]
    str_artist_clearart: Option<String>,
    #[serde(rename = "strArtistWideThumb")]
    str_artist_wide_thumb: Option<String>,
    #[serde(rename = "strArtistFanart")]
    str_artist_fanart: Option<String>,
    #[serde(rename = "strArtistFanart2")]
    str_artist_fanart2: Option<String>,
    #[serde(rename = "strArtistFanart3")]
    str_artist_fanart3: Option<String>,
    #[serde(rename = "strArtistFanart4")]
    str_artist_fanart4: Option<String>,
    #[serde(rename = "strArtistBanner")]
    str_artist_banner: Option<String>,
    #[serde(rename = "strBiographyEN")]
    str_biography_en: Option<String>,
}

pub struct TheAudioDBClient {
    client: Client,
}

impl TheAudioDBClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 (https://github.com/music-artist-curator)")
                .build()
                .unwrap_or_else(|_| Client::new()),
        }
    }

    /// Search for artist images on TheAudioDB
    pub async fn search_artist(&self, artist_name: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let url = format!(
            "{}/search.php?s={}",
            TADB_API_BASE,
            urlencoding::encode(artist_name)
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("TheAudioDB request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("TheAudioDB API error: {}", response.status()));
        }

        let search_response: TADBSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse TheAudioDB response: {}", e))?;

        let artists = match search_response.artists {
            Some(artists) => artists,
            None => return Ok(vec![]),
        };

        let mut results: Vec<SearchResult> = Vec::new();
        let mut seen_urls: HashSet<String> = HashSet::new();

        for artist in artists {
            let artist_name = artist.str_artist.clone().unwrap_or_default();
            let artist_id = artist.id_artist.clone().unwrap_or_default();

            // Process all available image types
            let image_sources = vec![
                (artist.str_artist_fanart.as_ref(), "Fanart", 1280, 720),
                (artist.str_artist_fanart2.as_ref(), "Fanart 2", 1280, 720),
                (artist.str_artist_fanart3.as_ref(), "Fanart 3", 1280, 720),
                (artist.str_artist_fanart4.as_ref(), "Fanart 4", 1280, 720),
                (artist.str_artist_wide_thumb.as_ref(), "Wide Thumbnail", 1000, 562),
                (artist.str_artist_thumb.as_ref(), "Thumbnail", 700, 700),
                (artist.str_artist_clearart.as_ref(), "Clear Art", 1000, 562),
                (artist.str_artist_logo.as_ref(), "Logo", 800, 310),
                (artist.str_artist_banner.as_ref(), "Banner", 1000, 185),
                (artist.str_artist_cutout.as_ref(), "Cutout", 512, 512),
            ];

            for (url_opt, image_type, width, height) in image_sources {
                if results.len() >= per_page as usize {
                    break;
                }

                if let Some(url) = url_opt {
                    if url.is_empty() || seen_urls.contains(url) {
                        continue;
                    }
                    seen_urls.insert(url.clone());

                    // Generate a unique ID from the URL
                    let source_id = url.split('/').last()
                        .unwrap_or(&artist_id)
                        .replace(".jpg", "")
                        .replace(".png", "");

                    results.push(SearchResult {
                        source: "theaudiodb".to_string(),
                        source_id,
                        source_url: format!("https://www.theaudiodb.com/artist/{}", artist_id),
                        download_url: url.clone(),
                        thumbnail_url: self.get_thumbnail_url(url),
                        width,
                        height,
                        photographer_name: Some("TheAudioDB Community".to_string()),
                        photographer_url: Some("https://www.theaudiodb.com".to_string()),
                        license_type: "TheAudioDB Community License".to_string(),
                        description: Some(format!("{} - {}", artist_name, image_type)),
                    });
                }
            }
        }

        // Sort by resolution (highest first)
        results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(results)
    }

    /// Generate a thumbnail URL (TheAudioDB provides /preview/ versions for some images)
    fn get_thumbnail_url(&self, original_url: &str) -> String {
        // TheAudioDB uses similar URL structure
        // We can try adding /preview/ but for now just return original as thumbnail
        // The images are already reasonably sized
        original_url.to_string()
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

impl Default for TheAudioDBClient {
    fn default() -> Self {
        Self::new()
    }
}

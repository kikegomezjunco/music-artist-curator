use super::SearchResult;
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

const FANART_TV_API_BASE: &str = "https://webservice.fanart.tv/v3";

#[derive(Debug, Deserialize)]
struct FanartArtistResponse {
    name: Option<String>,
    mbid_id: Option<String>,
    #[serde(default)]
    artistbackground: Vec<FanartImage>,
    #[serde(default)]
    artistthumb: Vec<FanartImage>,
    #[serde(default)]
    hdmusiclogo: Vec<FanartImage>,
    #[serde(default)]
    musiclogo: Vec<FanartImage>,
    #[serde(default)]
    musicbanner: Vec<FanartImage>,
}

#[derive(Debug, Deserialize)]
struct FanartImage {
    id: String,
    url: String,
    #[serde(default)]
    likes: String,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzSearchResponse {
    artists: Option<Vec<MusicBrainzArtist>>,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzArtist {
    id: String,
    name: String,
    score: Option<u32>,
}

pub struct FanartTvClient {
    client: Client,
    api_key: String,
}

impl FanartTvClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 (https://github.com/music-artist-curator)")
                .build()
                .unwrap_or_else(|_| Client::new()),
            api_key,
        }
    }

    /// Search for artist images on Fanart.tv
    /// First looks up the artist MBID via MusicBrainz, then fetches artwork
    pub async fn search_artist(&self, artist_name: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        // First, get the MusicBrainz ID for this artist
        let mbid = self.lookup_artist_mbid(artist_name).await?;

        if mbid.is_none() {
            return Ok(vec![]);
        }

        let mbid = mbid.unwrap();

        // Now fetch artwork from Fanart.tv using the MBID
        self.get_artist_images(&mbid, artist_name, per_page).await
    }

    /// Look up an artist's MusicBrainz ID by name
    async fn lookup_artist_mbid(&self, artist_name: &str) -> Result<Option<String>, String> {
        let url = format!(
            "https://musicbrainz.org/ws/2/artist/?query=artist:{}&fmt=json&limit=1",
            urlencoding::encode(artist_name)
        );

        let response = self.client
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|e| format!("MusicBrainz lookup failed: {}", e))?;

        if !response.status().is_success() {
            return Ok(None);
        }

        let search_response: MusicBrainzSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse MusicBrainz response: {}", e))?;

        Ok(search_response.artists
            .and_then(|artists| artists.into_iter().next())
            .map(|artist| artist.id))
    }

    /// Get artist images from Fanart.tv using their MBID
    async fn get_artist_images(&self, mbid: &str, artist_name: &str, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let url = format!(
            "{}/music/{}?api_key={}",
            FANART_TV_API_BASE,
            mbid,
            self.api_key
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Fanart.tv request failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            if status.as_u16() == 404 {
                // Artist not found on Fanart.tv - this is normal for lesser-known artists
                return Ok(vec![]);
            }
            return Err(format!("Fanart.tv API error: {}", status));
        }

        let artist_response: FanartArtistResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Fanart.tv response: {}", e))?;

        let mut results: Vec<SearchResult> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();

        // Process artistbackground images (typically 1920x1080)
        for image in artist_response.artistbackground {
            if seen_ids.contains(&image.id) || results.len() >= per_page as usize {
                continue;
            }
            seen_ids.insert(image.id.clone());

            results.push(SearchResult {
                source: "fanart.tv".to_string(),
                source_id: image.id.clone(),
                source_url: format!("https://fanart.tv/artist/{}", mbid),
                download_url: image.url.clone(),
                thumbnail_url: self.get_thumbnail_url(&image.url),
                width: 1920, // Standard artistbackground size
                height: 1080,
                photographer_name: Some("Fanart.tv Community".to_string()),
                photographer_url: Some("https://fanart.tv".to_string()),
                license_type: "Fanart.tv Community License".to_string(),
                description: Some(format!("{} - Artist Background", artist_name)),
            });
        }

        // Process artistthumb images (typically 1000x1000)
        for image in artist_response.artistthumb {
            if seen_ids.contains(&image.id) || results.len() >= per_page as usize {
                continue;
            }
            seen_ids.insert(image.id.clone());

            results.push(SearchResult {
                source: "fanart.tv".to_string(),
                source_id: image.id.clone(),
                source_url: format!("https://fanart.tv/artist/{}", mbid),
                download_url: image.url.clone(),
                thumbnail_url: self.get_thumbnail_url(&image.url),
                width: 1000, // Standard artistthumb size
                height: 1000,
                photographer_name: Some("Fanart.tv Community".to_string()),
                photographer_url: Some("https://fanart.tv".to_string()),
                license_type: "Fanart.tv Community License".to_string(),
                description: Some(format!("{} - Artist Thumbnail", artist_name)),
            });
        }

        // Process hdmusiclogo images (typically 800x310)
        for image in artist_response.hdmusiclogo {
            if seen_ids.contains(&image.id) || results.len() >= per_page as usize {
                continue;
            }
            seen_ids.insert(image.id.clone());

            results.push(SearchResult {
                source: "fanart.tv".to_string(),
                source_id: image.id.clone(),
                source_url: format!("https://fanart.tv/artist/{}", mbid),
                download_url: image.url.clone(),
                thumbnail_url: self.get_thumbnail_url(&image.url),
                width: 800, // Standard hdmusiclogo size
                height: 310,
                photographer_name: Some("Fanart.tv Community".to_string()),
                photographer_url: Some("https://fanart.tv".to_string()),
                license_type: "Fanart.tv Community License".to_string(),
                description: Some(format!("{} - HD Music Logo", artist_name)),
            });
        }

        // Process musicbanner images (typically 1000x185)
        for image in artist_response.musicbanner {
            if seen_ids.contains(&image.id) || results.len() >= per_page as usize {
                continue;
            }
            seen_ids.insert(image.id.clone());

            results.push(SearchResult {
                source: "fanart.tv".to_string(),
                source_id: image.id.clone(),
                source_url: format!("https://fanart.tv/artist/{}", mbid),
                download_url: image.url.clone(),
                thumbnail_url: self.get_thumbnail_url(&image.url),
                width: 1000, // Standard musicbanner size
                height: 185,
                photographer_name: Some("Fanart.tv Community".to_string()),
                photographer_url: Some("https://fanart.tv".to_string()),
                license_type: "Fanart.tv Community License".to_string(),
                description: Some(format!("{} - Music Banner", artist_name)),
            });
        }

        // Sort by resolution (highest first)
        results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        Ok(results)
    }

    /// Generate a thumbnail URL (Fanart.tv provides /preview/ versions)
    fn get_thumbnail_url(&self, original_url: &str) -> String {
        // Fanart.tv URLs can be converted to previews by adding /preview/ before the filename
        // Example: https://assets.fanart.tv/fanart/music/abc/artistbackground/image.jpg
        // Preview: https://assets.fanart.tv/fanart/music/abc/artistbackground/preview/image.jpg
        if let Some(last_slash) = original_url.rfind('/') {
            let (base, filename) = original_url.split_at(last_slash);
            format!("{}/preview{}", base, filename)
        } else {
            original_url.to_string()
        }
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

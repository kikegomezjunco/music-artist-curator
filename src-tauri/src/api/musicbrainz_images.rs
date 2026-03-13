use super::{SearchParams, SearchResult};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

/// MusicBrainz artist search response
#[derive(Debug, Deserialize)]
struct MusicBrainzArtistSearchResponse {
    artists: Option<Vec<MusicBrainzArtist>>,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzArtist {
    id: String,
    name: String,
    #[serde(default)]
    score: u32,
    #[serde(default)]
    relations: Vec<MusicBrainzRelation>,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzRelation {
    #[serde(rename = "type")]
    relation_type: Option<String>,
    url: Option<MusicBrainzUrl>,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzUrl {
    resource: Option<String>,
}

/// Cover Art Archive response
#[derive(Debug, Deserialize)]
struct CoverArtArchiveResponse {
    images: Vec<CoverArtImage>,
}

#[derive(Debug, Deserialize)]
struct CoverArtImage {
    id: String,
    image: String,
    thumbnails: CoverArtThumbnails,
    front: bool,
    back: bool,
    #[serde(default)]
    types: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct CoverArtThumbnails {
    small: Option<String>,
    large: Option<String>,
    #[serde(rename = "500")]
    size_500: Option<String>,
    #[serde(rename = "1200")]
    size_1200: Option<String>,
}

/// Release group for getting cover art
#[derive(Debug, Deserialize)]
struct MusicBrainzReleaseGroupResponse {
    #[serde(rename = "release-groups")]
    release_groups: Option<Vec<MusicBrainzReleaseGroup>>,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzReleaseGroup {
    id: String,
    title: String,
    #[serde(rename = "primary-type")]
    primary_type: Option<String>,
}

/// Wikimedia Commons category members response
#[derive(Debug, Deserialize)]
struct WikimediaCategoryResponse {
    query: Option<WikimediaCategoryQuery>,
}

#[derive(Debug, Deserialize)]
struct WikimediaCategoryQuery {
    categorymembers: Option<Vec<WikimediaCategoryMember>>,
}

#[derive(Debug, Deserialize)]
struct WikimediaCategoryMember {
    pageid: i64,
    title: String,
}

pub struct MusicBrainzImagesClient {
    client: Client,
}

impl MusicBrainzImagesClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 (https://github.com/music-artist-curator; contact@example.com)")
                .build()
                .unwrap_or_else(|_| Client::new()),
        }
    }

    /// Search for music artist images from MusicBrainz and related sources
    /// Returns images from Cover Art Archive and linked Wikimedia Commons
    pub async fn search_artist_images(&self, artist_name: &str, min_width: u32, min_height: u32, per_page: u32) -> Result<Vec<SearchResult>, String> {
        let mut all_results: Vec<SearchResult> = Vec::new();
        let mut seen_ids: HashSet<String> = HashSet::new();

        // Step 1: Search for artist in MusicBrainz
        let artist_mbid = self.search_artist(artist_name).await?;

        if let Some(mbid) = artist_mbid {
            // Step 2: Get artist details with relations
            let relations = self.get_artist_relations(&mbid).await?;

            // Step 3: Find Wikimedia Commons links and get images from there
            for relation in relations {
                if let Some(url) = relation {
                    if url.contains("commons.wikimedia.org") {
                        // Extract category or file name and fetch images
                        let wiki_results = self.fetch_wikimedia_images(&url, min_width, min_height).await?;
                        for result in wiki_results {
                            if !seen_ids.contains(&result.source_id) {
                                seen_ids.insert(result.source_id.clone());
                                all_results.push(result);
                            }
                        }
                    }
                }
            }

            // Step 4: Get release groups for cover art
            let release_groups = self.get_artist_release_groups(&mbid, 10).await?;
            for release_group_id in release_groups {
                if let Ok(cover_results) = self.get_cover_art(&release_group_id, min_width, min_height).await {
                    for result in cover_results {
                        if !seen_ids.contains(&result.source_id) {
                            seen_ids.insert(result.source_id.clone());
                            all_results.push(result);
                        }
                    }
                }
                // Rate limiting
                tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            }
        }

        // Sort by resolution
        all_results.sort_by(|a, b| (b.width * b.height).cmp(&(a.width * a.height)));

        // Limit results
        all_results.truncate(per_page as usize);

        Ok(all_results)
    }

    /// Search for an artist by name and return the MusicBrainz ID
    async fn search_artist(&self, name: &str) -> Result<Option<String>, String> {
        let url = format!(
            "https://musicbrainz.org/ws/2/artist/?query=artist:{}&fmt=json&limit=5",
            urlencoding::encode(name)
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("MusicBrainz request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("MusicBrainz API error: {}", response.status()));
        }

        let search_response: MusicBrainzArtistSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse MusicBrainz response: {}", e))?;

        // Return the best match (highest score)
        if let Some(artists) = search_response.artists {
            if let Some(artist) = artists.into_iter()
                .filter(|a| a.score >= 90)
                .max_by_key(|a| a.score) {
                return Ok(Some(artist.id));
            }
        }

        Ok(None)
    }

    /// Get artist relations from MusicBrainz (including Wikimedia Commons links)
    async fn get_artist_relations(&self, mbid: &str) -> Result<Vec<Option<String>>, String> {
        let url = format!(
            "https://musicbrainz.org/ws/2/artist/{}?inc=url-rels&fmt=json",
            mbid
        );

        // Rate limiting for MusicBrainz
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("MusicBrainz request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("MusicBrainz API error: {}", response.status()));
        }

        #[derive(Debug, Deserialize)]
        struct ArtistResponse {
            #[serde(default)]
            relations: Vec<MusicBrainzRelation>,
        }

        let artist_response: ArtistResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse MusicBrainz response: {}", e))?;

        let urls: Vec<Option<String>> = artist_response.relations
            .into_iter()
            .filter(|r| {
                r.relation_type.as_deref() == Some("image") ||
                r.relation_type.as_deref() == Some("commons page") ||
                r.relation_type.as_deref() == Some("wikidata")
            })
            .map(|r| r.url.and_then(|u| u.resource))
            .collect();

        Ok(urls)
    }

    /// Get release groups for an artist
    async fn get_artist_release_groups(&self, mbid: &str, limit: u32) -> Result<Vec<String>, String> {
        let url = format!(
            "https://musicbrainz.org/ws/2/release-group?artist={}&type=album&limit={}&fmt=json",
            mbid,
            limit
        );

        // Rate limiting for MusicBrainz
        tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("MusicBrainz request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("MusicBrainz API error: {}", response.status()));
        }

        let release_response: MusicBrainzReleaseGroupResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse MusicBrainz response: {}", e))?;

        let ids: Vec<String> = release_response.release_groups
            .unwrap_or_default()
            .into_iter()
            .map(|rg| rg.id)
            .collect();

        Ok(ids)
    }

    /// Get cover art from Cover Art Archive
    async fn get_cover_art(&self, release_group_id: &str, min_width: u32, min_height: u32) -> Result<Vec<SearchResult>, String> {
        let url = format!(
            "https://coverartarchive.org/release-group/{}",
            release_group_id
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Cover Art Archive request failed: {}", e))?;

        if !response.status().is_success() {
            // 404 is common - no cover art available
            if response.status().as_u16() == 404 {
                return Ok(vec![]);
            }
            return Err(format!("Cover Art Archive API error: {}", response.status()));
        }

        let caa_response: CoverArtArchiveResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Cover Art Archive response: {}", e))?;

        let results: Vec<SearchResult> = caa_response.images
            .into_iter()
            .filter_map(|image| {
                // Cover art is typically square, but we'll include front covers
                // since they're high quality promotional images
                if !image.front {
                    return None;
                }

                // Cover Art Archive images are typically 500x500 to 3000x3000
                // We'll estimate dimensions since CAA doesn't provide them
                let estimated_width = 1200;
                let estimated_height = 1200;

                // Skip if strict dimensions are required and this is album art (square)
                // Album art won't meet the landscape requirement
                if min_width > 1200 && min_height > 1200 {
                    return None;
                }

                let thumbnail_url = image.thumbnails.size_500
                    .or(image.thumbnails.large.clone())
                    .or(image.thumbnails.small.clone())
                    .unwrap_or_else(|| image.image.clone());

                Some(SearchResult {
                    source: "musicbrainz".to_string(),
                    source_id: format!("caa-{}-{}", release_group_id, image.id),
                    source_url: format!("https://musicbrainz.org/release-group/{}", release_group_id),
                    download_url: image.image,
                    thumbnail_url,
                    width: estimated_width,
                    height: estimated_height,
                    photographer_name: Some("Cover Art Archive".to_string()),
                    photographer_url: Some("https://coverartarchive.org".to_string()),
                    license_type: "Various (check source)".to_string(),
                    description: Some(format!("Album cover art from MusicBrainz")),
                })
            })
            .collect();

        Ok(results)
    }

    /// Fetch images from a Wikimedia Commons category or page
    async fn fetch_wikimedia_images(&self, wikimedia_url: &str, min_width: u32, min_height: u32) -> Result<Vec<SearchResult>, String> {
        // Extract category name from URL
        // Example: https://commons.wikimedia.org/wiki/Category:Radiohead
        let category = if wikimedia_url.contains("/wiki/Category:") {
            wikimedia_url.split("/wiki/").last().map(|s| s.to_string())
        } else if wikimedia_url.contains("/wiki/") {
            // It might be a gallery page
            wikimedia_url.split("/wiki/").last().map(|s| format!("Category:{}", s))
        } else {
            None
        };

        let Some(category_name) = category else {
            return Ok(vec![]);
        };

        // Get category members (files)
        let url = format!(
            "https://commons.wikimedia.org/w/api.php?action=query\
            &list=categorymembers&cmtitle={}\
            &cmtype=file&cmlimit=50&format=json",
            urlencoding::encode(&category_name)
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Wikimedia request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Wikimedia API error: {}", response.status()));
        }

        let cat_response: WikimediaCategoryResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse Wikimedia response: {}", e))?;

        let members = cat_response.query
            .and_then(|q| q.categorymembers)
            .unwrap_or_default();

        if members.is_empty() {
            return Ok(vec![]);
        }

        // Get image info for these files
        let titles: Vec<String> = members.into_iter().map(|m| m.title).collect();
        self.fetch_wikimedia_image_info(&titles, min_width, min_height).await
    }

    /// Fetch detailed image info for Wikimedia files
    async fn fetch_wikimedia_image_info(&self, titles: &[String], min_width: u32, min_height: u32) -> Result<Vec<SearchResult>, String> {
        let mut results: Vec<SearchResult> = Vec::new();

        // Process in batches of 50
        for chunk in titles.chunks(50) {
            let titles_param = chunk.join("|");
            let url = format!(
                "https://commons.wikimedia.org/w/api.php?action=query\
                &titles={}\
                &prop=imageinfo&iiprop=url|size|user|extmetadata\
                &iiurlwidth=640&format=json",
                urlencoding::encode(&titles_param)
            );

            let response = self.client
                .get(&url)
                .send()
                .await
                .map_err(|e| format!("Wikimedia request failed: {}", e))?;

            if !response.status().is_success() {
                continue;
            }

            #[derive(Debug, Deserialize)]
            struct WikiResponse {
                query: Option<WikiQuery>,
            }

            #[derive(Debug, Deserialize)]
            struct WikiQuery {
                pages: Option<std::collections::HashMap<String, WikiPage>>,
            }

            #[derive(Debug, Deserialize)]
            struct WikiPage {
                title: Option<String>,
                imageinfo: Option<Vec<WikiImageInfo>>,
            }

            #[derive(Debug, Deserialize)]
            struct WikiImageInfo {
                url: Option<String>,
                descriptionurl: Option<String>,
                width: Option<u32>,
                height: Option<u32>,
                user: Option<String>,
                thumburl: Option<String>,
                extmetadata: Option<WikiExtMetadata>,
            }

            #[derive(Debug, Deserialize)]
            struct WikiExtMetadata {
                #[serde(rename = "LicenseShortName")]
                license_short_name: Option<WikiMetaValue>,
                #[serde(rename = "Artist")]
                artist: Option<WikiMetaValue>,
            }

            #[derive(Debug, Deserialize)]
            struct WikiMetaValue {
                value: Option<String>,
            }

            let wiki_response: WikiResponse = match response.json().await {
                Ok(r) => r,
                Err(_) => continue,
            };

            if let Some(query) = wiki_response.query {
                if let Some(pages) = query.pages {
                    for page in pages.into_values() {
                        if let Some(imageinfo) = page.imageinfo {
                            if let Some(info) = imageinfo.into_iter().next() {
                                let width = info.width.unwrap_or(0);
                                let height = info.height.unwrap_or(0);

                                // Apply filters: 1920x1080 min, landscape, aspect > 1.2
                                let actual_min_width = min_width.max(1920);
                                let actual_min_height = min_height.max(1080);

                                if width < actual_min_width || height < actual_min_height {
                                    continue;
                                }

                                if width <= height {
                                    continue;
                                }

                                let aspect_ratio = width as f64 / height as f64;
                                if aspect_ratio <= 1.2 {
                                    continue;
                                }

                                let license = info.extmetadata.as_ref()
                                    .and_then(|m| m.license_short_name.as_ref())
                                    .and_then(|l| l.value.clone())
                                    .unwrap_or_else(|| "Unknown".to_string());

                                // Only allow CC licenses
                                let allowed_licenses = ["CC0", "CC BY", "CC BY-SA", "Public domain", "PD"];
                                if !allowed_licenses.iter().any(|l| license.contains(l)) {
                                    continue;
                                }

                                let artist = info.extmetadata.as_ref()
                                    .and_then(|m| m.artist.as_ref())
                                    .and_then(|a| a.value.clone())
                                    .map(|a| {
                                        regex::Regex::new(r"<[^>]*>")
                                            .ok()
                                            .map(|r| r.replace_all(&a, "").to_string())
                                            .unwrap_or(a)
                                    });

                                let title = page.title.unwrap_or_default();
                                let source_id = title.replace("File:", "");

                                if let Some(download_url) = info.url {
                                    results.push(SearchResult {
                                        source: "musicbrainz".to_string(),
                                        source_id: format!("wiki-{}", source_id),
                                        source_url: info.descriptionurl.unwrap_or_else(|| {
                                            format!("https://commons.wikimedia.org/wiki/{}", urlencoding::encode(&title))
                                        }),
                                        download_url,
                                        thumbnail_url: info.thumburl.unwrap_or_default(),
                                        width,
                                        height,
                                        photographer_name: artist.or(info.user),
                                        photographer_url: None,
                                        license_type: license,
                                        description: Some(format!("Via MusicBrainz - Wikimedia Commons")),
                                    });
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
}

impl Default for MusicBrainzImagesClient {
    fn default() -> Self {
        Self::new()
    }
}

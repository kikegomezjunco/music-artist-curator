use reqwest::Client;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct ArtistInfo {
    pub name: String,
    pub musicbrainz_id: Option<String>,
    pub popularity_score: i32,
}

// ============= Last.fm =============

#[derive(Debug, Deserialize)]
struct LastFmTopArtistsResponse {
    artists: LastFmArtistsContainer,
}

#[derive(Debug, Deserialize)]
struct LastFmArtistsContainer {
    artist: Vec<LastFmArtist>,
}

#[derive(Debug, Deserialize)]
struct LastFmArtist {
    name: String,
    mbid: Option<String>,
    playcount: Option<String>,
    listeners: Option<String>,
}

pub struct LastFmClient {
    client: Client,
    api_key: String,
}

impl LastFmClient {
    pub fn new(api_key: String) -> Self {
        Self {
            client: Client::new(),
            api_key,
        }
    }

    /// Fetch top artists from Last.fm
    pub async fn get_top_artists(&self, limit: u32, page: u32) -> Result<Vec<ArtistInfo>, String> {
        let url = format!(
            "https://ws.audioscrobbler.com/2.0/?method=chart.gettopartists&api_key={}&format=json&limit={}&page={}",
            self.api_key, limit, page
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("Last.fm API error: {}", response.status()));
        }

        let data: LastFmTopArtistsResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let artists: Vec<ArtistInfo> = data.artists.artist
            .into_iter()
            .enumerate()
            .map(|(index, artist)| {
                // Calculate popularity score based on position and listeners
                let base_score = 1000 - (page - 1) * limit as u32 - index as u32;
                let listeners: i32 = artist.listeners
                    .and_then(|l| l.parse().ok())
                    .unwrap_or(0);
                let score = base_score as i32 + (listeners / 100_000);

                ArtistInfo {
                    name: artist.name,
                    musicbrainz_id: artist.mbid.filter(|s| !s.is_empty()),
                    popularity_score: score,
                }
            })
            .collect();

        Ok(artists)
    }

    /// Fetch all top artists (up to 1000)
    pub async fn get_all_top_artists(&self, total: u32) -> Result<Vec<ArtistInfo>, String> {
        let mut all_artists = Vec::new();
        let per_page = 100;
        let pages = (total + per_page - 1) / per_page;

        for page in 1..=pages {
            match self.get_top_artists(per_page, page).await {
                Ok(artists) => {
                    all_artists.extend(artists);
                    if all_artists.len() >= total as usize {
                        break;
                    }
                }
                Err(e) => {
                    log::error!("Failed to fetch page {}: {}", page, e);
                    // Continue with next page
                }
            }

            // Rate limiting: wait a bit between requests
            tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        }

        all_artists.truncate(total as usize);
        Ok(all_artists)
    }
}

// ============= MusicBrainz =============

#[derive(Debug, Deserialize)]
struct MusicBrainzArtistSearchResponse {
    artists: Vec<MusicBrainzArtist>,
    count: u32,
}

#[derive(Debug, Deserialize)]
struct MusicBrainzArtist {
    id: String,
    name: String,
    score: Option<u32>,
    #[serde(rename = "type")]
    artist_type: Option<String>,
    country: Option<String>,
}

pub struct MusicBrainzClient {
    client: Client,
}

impl MusicBrainzClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent("MusicArtistCurator/1.0 (https://github.com/your-repo; your@email.com)")
                .build()
                .unwrap_or_else(|_| Client::new()),
        }
    }

    /// Search for artists by name
    pub async fn search_artist(&self, name: &str) -> Result<Option<ArtistInfo>, String> {
        let url = format!(
            "https://musicbrainz.org/ws/2/artist/?query=artist:{}&fmt=json&limit=1",
            urlencoding::encode(name)
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("MusicBrainz API error: {}", response.status()));
        }

        let data: MusicBrainzArtistSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        Ok(data.artists.into_iter().next().map(|artist| {
            ArtistInfo {
                name: artist.name,
                musicbrainz_id: Some(artist.id),
                popularity_score: artist.score.unwrap_or(50) as i32,
            }
        }))
    }

    /// Fetch popular artists from MusicBrainz
    /// Note: MusicBrainz doesn't have a "top artists" endpoint, so we use
    /// tag-based searches for popular genres
    pub async fn get_popular_artists(&self, limit: u32, offset: u32) -> Result<Vec<ArtistInfo>, String> {
        // Search for artists with high ratings
        let url = format!(
            "https://musicbrainz.org/ws/2/artist?query=*&fmt=json&limit={}&offset={}",
            limit.min(100),
            offset
        );

        let response = self.client
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("Request failed: {}", e))?;

        if !response.status().is_success() {
            return Err(format!("MusicBrainz API error: {}", response.status()));
        }

        let data: MusicBrainzArtistSearchResponse = response
            .json()
            .await
            .map_err(|e| format!("Failed to parse response: {}", e))?;

        let artists: Vec<ArtistInfo> = data.artists
            .into_iter()
            .filter(|a| a.artist_type.as_deref() == Some("Person") || a.artist_type.as_deref() == Some("Group"))
            .map(|artist| {
                ArtistInfo {
                    name: artist.name,
                    musicbrainz_id: Some(artist.id),
                    popularity_score: artist.score.unwrap_or(50) as i32,
                }
            })
            .collect();

        Ok(artists)
    }
}

impl Default for MusicBrainzClient {
    fn default() -> Self {
        Self::new()
    }
}

// ============= Artist Seeder =============

pub struct ArtistSeeder {
    lastfm: Option<LastFmClient>,
    musicbrainz: MusicBrainzClient,
}

impl ArtistSeeder {
    pub fn new(lastfm_api_key: Option<String>) -> Self {
        Self {
            lastfm: lastfm_api_key.map(LastFmClient::new),
            musicbrainz: MusicBrainzClient::new(),
        }
    }

    /// Seed artists from multiple sources
    pub async fn seed_artists(&self, target_count: u32) -> Result<Vec<ArtistInfo>, String> {
        let mut all_artists: Vec<ArtistInfo> = Vec::new();
        let mut seen_names: HashSet<String> = HashSet::new();

        // 1. Get artists from Last.fm (if API key available)
        if let Some(lastfm) = &self.lastfm {
            log::info!("Fetching artists from Last.fm...");
            match lastfm.get_all_top_artists(1000).await {
                Ok(artists) => {
                    for artist in artists {
                        let normalized = normalize_artist_name(&artist.name);
                        if !seen_names.contains(&normalized) {
                            seen_names.insert(normalized);
                            all_artists.push(artist);
                        }
                    }
                    log::info!("Got {} artists from Last.fm", all_artists.len());
                }
                Err(e) => {
                    log::error!("Failed to fetch from Last.fm: {}", e);
                }
            }
        }

        // 2. Get additional artists from MusicBrainz if needed
        let remaining = target_count.saturating_sub(all_artists.len() as u32);
        if remaining > 0 {
            log::info!("Fetching {} more artists from MusicBrainz...", remaining);
            let mut offset = 0;

            while all_artists.len() < target_count as usize {
                match self.musicbrainz.get_popular_artists(100, offset).await {
                    Ok(artists) => {
                        if artists.is_empty() {
                            break;
                        }

                        for artist in artists {
                            let normalized = normalize_artist_name(&artist.name);
                            if !seen_names.contains(&normalized) {
                                seen_names.insert(normalized);
                                all_artists.push(artist);

                                if all_artists.len() >= target_count as usize {
                                    break;
                                }
                            }
                        }

                        offset += 100;
                    }
                    Err(e) => {
                        log::error!("Failed to fetch from MusicBrainz: {}", e);
                        break;
                    }
                }

                // Rate limiting
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }

            log::info!("Total artists after MusicBrainz: {}", all_artists.len());
        }

        // Sort by popularity score
        all_artists.sort_by(|a, b| b.popularity_score.cmp(&a.popularity_score));

        Ok(all_artists)
    }

    /// Enrich an artist with MusicBrainz data
    pub async fn enrich_artist(&self, name: &str) -> Result<Option<String>, String> {
        match self.musicbrainz.search_artist(name).await {
            Ok(Some(artist)) => Ok(artist.musicbrainz_id),
            Ok(None) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

fn normalize_artist_name(name: &str) -> String {
    name.to_lowercase()
        .trim()
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

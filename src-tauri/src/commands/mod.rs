use crate::db::{Artist, ArtistStats, Database, Image, Settings};
use crate::processors::{ImageMetadata, ImageProcessor, ValidationResult};
use crate::api::{SearchParams, SearchResult, ApiConfig};
use crate::api::rate_limiter::RateLimiter;
use crate::api::unsplash::UnsplashClient;
use crate::api::pexels::PexelsClient;
use crate::api::flickr::FlickrClient;
use crate::api::wikimedia::WikimediaClient;
use crate::api::musicbrainz_images::MusicBrainzImagesClient;
use crate::api::google_images::GoogleImagesClient;
use crate::api::artist_seeding::{ArtistSeeder, MusicBrainzClient};
use crate::api::spotify::SpotifyClient;
use crate::api::fanart_tv::FanartTvClient;
use crate::api::theaudiodb::TheAudioDBClient;
use crate::api::muzooka::MuzookaClient;
use crate::api::discogs::DiscogsClient;
use crate::sync::{R2Client, R2Config, ManifestImage, generate_manifest, generate_credits};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::State;
use tokio::sync::Mutex;

pub struct AppState {
    pub db: Database,
    pub rate_limiter: RateLimiter,
    pub api_config: Mutex<ApiConfig>,
    pub r2_client: Mutex<Option<R2Client>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DashboardStats {
    pub total_artists: i32,
    pub pending: i32,
    pub in_progress: i32,
    pub completed: i32,
    pub needs_more: i32,
    pub total_images: i32,
    pub approved_images: i32,
}

// ============= Artist Commands =============

#[tauri::command]
pub fn create_artist(
    state: State<'_, AppState>,
    name: String,
    spotify_id: Option<String>,
    musicbrainz_id: Option<String>,
    popularity_score: Option<i32>,
) -> Result<i64, String> {
    state.db
        .create_artist(
            &name,
            spotify_id.as_deref(),
            musicbrainz_id.as_deref(),
            popularity_score.unwrap_or(0),
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_artist(state: State<'_, AppState>, id: i64) -> Result<Option<Artist>, String> {
    state.db.get_artist(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_artist_by_slug(state: State<'_, AppState>, slug: String) -> Result<Option<Artist>, String> {
    state.db.get_artist_by_slug(&slug).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_artists(
    state: State<'_, AppState>,
    status_filter: Option<String>,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<Vec<Artist>, String> {
    state.db
        .list_artists(status_filter.as_deref(), limit.unwrap_or(50), offset.unwrap_or(0))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn search_artists(
    state: State<'_, AppState>,
    query: String,
    limit: Option<i32>,
) -> Result<Vec<Artist>, String> {
    state.db
        .search_artists(&query, limit.unwrap_or(20))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn update_artist_status(
    state: State<'_, AppState>,
    id: i64,
    status: String,
) -> Result<(), String> {
    state.db
        .update_artist_status(id, &status)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_artist_stats(state: State<'_, AppState>, artist_id: i64) -> Result<ArtistStats, String> {
    state.db.get_artist_stats(artist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_dashboard_stats(state: State<'_, AppState>) -> Result<DashboardStats, String> {
    let total = state.db.count_artists(None).map_err(|e| e.to_string())?;
    let pending = state.db.count_artists(Some("pending")).map_err(|e| e.to_string())?;
    let in_progress = state.db.count_artists(Some("in_progress")).map_err(|e| e.to_string())?;
    let completed = state.db.count_artists(Some("completed")).map_err(|e| e.to_string())?;
    let needs_more = state.db.count_artists(Some("needs_more")).map_err(|e| e.to_string())?;

    // For total images, we'd need to add a method to count all images
    // For now, returning 0
    Ok(DashboardStats {
        total_artists: total,
        pending,
        in_progress,
        completed,
        needs_more,
        total_images: 0,
        approved_images: 0,
    })
}

// ============= Image Commands =============

#[tauri::command]
pub fn create_image(
    state: State<'_, AppState>,
    artist_id: i64,
    filename: String,
    source: String,
    width: i32,
    height: i32,
    source_id: Option<String>,
    source_url: Option<String>,
    photographer_name: Option<String>,
    photographer_url: Option<String>,
    license_type: Option<String>,
    local_path: Option<String>,
) -> Result<i64, String> {
    state.db
        .create_image(
            artist_id,
            &filename,
            &source,
            width,
            height,
            source_id.as_deref(),
            source_url.as_deref(),
            photographer_name.as_deref(),
            photographer_url.as_deref(),
            license_type.as_deref(),
            local_path.as_deref(),
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_image(state: State<'_, AppState>, id: i64) -> Result<Option<Image>, String> {
    state.db.get_image(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_candidate_images(
    state: State<'_, AppState>,
    artist_id: i64,
    limit: Option<i32>,
) -> Result<Vec<Image>, String> {
    state.db
        .get_candidate_images(artist_id, limit.unwrap_or(100))
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_approved_images(
    state: State<'_, AppState>,
    artist_id: i64,
) -> Result<Vec<Image>, String> {
    state.db.get_approved_images(artist_id).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn approve_image(state: State<'_, AppState>, id: i64, artist_slug: String) -> Result<(), String> {
    // Get the image
    let image = state.db.get_image(id).map_err(|e| e.to_string())?
        .ok_or("Image not found")?;

    if let Some(local_path) = &image.local_path {
        let source_path = PathBuf::from(local_path);
        let dest_dir = ImageProcessor::get_artist_curated_dir(&artist_slug);
        let dest_path = dest_dir.join(&image.filename);

        // Move image to curated folder
        ImageProcessor::move_image(&source_path, &dest_path)
            .map_err(|e| format!("Failed to move image: {}", e))?;

        // Update database
        state.db.update_image_status(id, "approved").map_err(|e| e.to_string())?;
        state.db.update_image_paths(id, Some(dest_path.to_str().unwrap_or("")), None, None)
            .map_err(|e| e.to_string())?;
    } else {
        // Just update status if no local path
        state.db.update_image_status(id, "approved").map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub fn reject_image(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    // Get the image
    let image = state.db.get_image(id).map_err(|e| e.to_string())?
        .ok_or("Image not found")?;

    // Delete the file if it exists
    if let Some(local_path) = &image.local_path {
        let path = PathBuf::from(local_path);
        let thumbnail_path = image.thumbnail_path.as_ref().map(|p| PathBuf::from(p));
        ImageProcessor::delete_image(&path, thumbnail_path.as_deref()).ok();
    }

    // Update status to rejected
    state.db.update_image_status(id, "rejected").map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_image(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    // Get the image
    let image = state.db.get_image(id).map_err(|e| e.to_string())?
        .ok_or("Image not found")?;

    // Delete the file if it exists
    if let Some(local_path) = &image.local_path {
        let path = PathBuf::from(local_path);
        let thumbnail_path = image.thumbnail_path.as_ref().map(|p| PathBuf::from(p));
        ImageProcessor::delete_image(&path, thumbnail_path.as_deref()).ok();
    }

    // Delete from database
    state.db.delete_image(id).map_err(|e| e.to_string())
}

// ============= Image Processing Commands =============

#[tauri::command]
pub fn validate_image(
    path: String,
    min_width: Option<u32>,
    min_height: Option<u32>,
    require_landscape: Option<bool>,
) -> Result<ValidationResult, String> {
    let path = PathBuf::from(path);
    Ok(ImageProcessor::validate_image(
        &path,
        min_width.unwrap_or(3840),
        min_height.unwrap_or(2160),
        require_landscape.unwrap_or(true),
    ))
}

#[tauri::command]
pub fn extract_metadata(path: String) -> Result<ImageMetadata, String> {
    let path = PathBuf::from(path);
    ImageProcessor::extract_metadata(&path)
}

#[tauri::command]
pub fn generate_thumbnail(
    source_path: String,
    dest_path: String,
    max_width: Option<u32>,
    max_height: Option<u32>,
) -> Result<(), String> {
    ImageProcessor::generate_thumbnail(
        &PathBuf::from(source_path),
        &PathBuf::from(dest_path),
        max_width.unwrap_or(640),
        max_height.unwrap_or(480),
    )
}

#[tauri::command]
pub fn init_directories() -> Result<(), String> {
    ImageProcessor::init_directories()
}

#[tauri::command]
pub fn get_base_dir() -> String {
    ImageProcessor::get_base_dir().to_string_lossy().to_string()
}

#[tauri::command]
pub fn get_artist_staging_dir(artist_slug: String) -> String {
    ImageProcessor::get_artist_staging_dir(&artist_slug)
        .to_string_lossy()
        .to_string()
}

#[tauri::command]
pub fn get_artist_curated_dir(artist_slug: String) -> String {
    ImageProcessor::get_artist_curated_dir(&artist_slug)
        .to_string_lossy()
        .to_string()
}

// ============= Import Commands =============

#[tauri::command]
pub async fn import_image_from_path(
    state: State<'_, AppState>,
    artist_id: i64,
    artist_slug: String,
    source_path: String,
) -> Result<i64, String> {
    let source = PathBuf::from(&source_path);

    // Validate the image
    let validation = ImageProcessor::validate_image(&source, 3840, 2160, true);
    if !validation.valid {
        return Err(format!("Image validation failed: {:?}", validation.errors));
    }

    // Extract metadata
    let metadata = ImageProcessor::extract_metadata(&source)?;

    // Generate filename
    let extension = source.extension()
        .and_then(|e| e.to_str())
        .unwrap_or("jpg");
    let filename = format!("{}.{}", uuid::Uuid::new_v4(), extension);

    // Copy to staging directory
    let staging_dir = ImageProcessor::get_artist_staging_dir(&artist_slug);
    std::fs::create_dir_all(&staging_dir).map_err(|e| e.to_string())?;
    let dest_path = staging_dir.join(&filename);

    ImageProcessor::copy_image(&source, &dest_path, None)?;

    // Generate thumbnail
    let thumb_dir = ImageProcessor::get_artist_thumbnails_dir(&artist_slug);
    std::fs::create_dir_all(&thumb_dir).map_err(|e| e.to_string())?;
    let thumb_path = thumb_dir.join(&filename);
    ImageProcessor::generate_thumbnail(&dest_path, &thumb_path, 640, 480)?;

    // Create database entry
    let image_id = state.db.create_image(
        artist_id,
        &filename,
        "manual",
        metadata.width as i32,
        metadata.height as i32,
        None,
        None,
        metadata.exif.as_ref().and_then(|e| e.artist.as_deref()),
        None,
        metadata.exif.as_ref().and_then(|e| e.copyright.as_deref()),
        Some(dest_path.to_str().unwrap_or("")),
    ).map_err(|e| e.to_string())?;

    // Update thumbnail path
    state.db.update_image_paths(
        image_id,
        None,
        None,
        Some(thumb_path.to_str().unwrap_or("")),
    ).map_err(|e| e.to_string())?;

    Ok(image_id)
}

/// Import an image from a URL
/// Downloads the image, validates it, and saves it with metadata
#[tauri::command]
pub async fn import_image_from_url(
    state: State<'_, AppState>,
    artist_id: i64,
    artist_slug: String,
    url: String,
    source_url: Option<String>,
    photographer_name: Option<String>,
    license_type: Option<String>,
) -> Result<i64, String> {
    // Create HTTP client
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
        .redirect(reqwest::redirect::Policy::limited(10))
        .build()
        .map_err(|e| format!("Failed to create client: {}", e))?;

    // Download the image
    log::info!("Downloading image from URL: {}", url);
    let response = client
        .get(&url)
        .header("Accept", "image/webp,image/apng,image/*,*/*;q=0.8")
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Download failed with status: {}", response.status()));
    }

    // Get content type to determine extension
    let content_type = response.headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/jpeg");

    let extension = match content_type {
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => "jpg",
    };

    let bytes = response.bytes().await
        .map_err(|e| format!("Failed to read response: {}", e))?;

    // Verify we got actual image data
    if bytes.len() < 1000 {
        return Err(format!("Downloaded file too small ({} bytes), may not be a valid image", bytes.len()));
    }

    // Generate filename and save to temp location first
    let filename = format!("{}.{}", uuid::Uuid::new_v4(), extension);
    let staging_dir = ImageProcessor::get_artist_staging_dir(&artist_slug);
    std::fs::create_dir_all(&staging_dir).map_err(|e| e.to_string())?;
    let dest_path = staging_dir.join(&filename);

    std::fs::write(&dest_path, &bytes).map_err(|e| e.to_string())?;

    // Extract metadata from the downloaded image
    let metadata = ImageProcessor::extract_metadata(&dest_path)?;

    // Validate the image - use relaxed requirements (1280x720)
    let validation = ImageProcessor::validate_image(&dest_path, 1280, 720, false);
    if !validation.valid {
        // Clean up the file
        std::fs::remove_file(&dest_path).ok();
        return Err(format!("Image validation failed: {:?}", validation.errors));
    }

    // Generate thumbnail
    let thumb_dir = ImageProcessor::get_artist_thumbnails_dir(&artist_slug);
    std::fs::create_dir_all(&thumb_dir).map_err(|e| e.to_string())?;
    let thumb_path = thumb_dir.join(&filename);
    ImageProcessor::generate_thumbnail(&dest_path, &thumb_path, 640, 480)?;

    // Create a unique source ID from the URL
    let source_id = url.split('/').last()
        .unwrap_or(&url)
        .chars()
        .take(100)
        .collect::<String>();

    // Create database entry
    let image_id = state.db.create_image(
        artist_id,
        &filename,
        "manual_url",
        metadata.width as i32,
        metadata.height as i32,
        Some(&source_id),
        source_url.as_deref().or(Some(&url)),
        photographer_name.as_deref(),
        None,
        license_type.as_deref().or(Some("Manual Import - Verify License")),
        Some(dest_path.to_str().unwrap_or("")),
    ).map_err(|e| e.to_string())?;

    // Update thumbnail path
    state.db.update_image_paths(
        image_id,
        None,
        None,
        Some(thumb_path.to_str().unwrap_or("")),
    ).map_err(|e| e.to_string())?;

    log::info!("Successfully imported image from URL: {} ({}x{})", url, metadata.width, metadata.height);

    Ok(image_id)
}

// ============= API Search Commands =============

#[tauri::command]
pub async fn search_unsplash(
    state: State<'_, AppState>,
    query: String,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let access_key = config.unsplash_access_key.clone()
        .ok_or("Unsplash API key not configured")?;

    if !state.rate_limiter.can_request("unsplash") {
        return Err("Rate limit exceeded for Unsplash API".to_string());
    }

    let client = UnsplashClient::new(access_key);
    let params = SearchParams {
        query,
        page: page.unwrap_or(1),
        per_page: per_page.unwrap_or(30),
        ..Default::default()
    };

    state.rate_limiter.record_request("unsplash");
    client.search(&params).await
}

#[tauri::command]
pub async fn search_pexels(
    state: State<'_, AppState>,
    query: String,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.pexels_api_key.clone()
        .ok_or("Pexels API key not configured")?;

    if !state.rate_limiter.can_request("pexels") {
        return Err("Rate limit exceeded for Pexels API".to_string());
    }

    let client = PexelsClient::new(api_key);
    let params = SearchParams {
        query,
        page: page.unwrap_or(1),
        per_page: per_page.unwrap_or(30),
        ..Default::default()
    };

    state.rate_limiter.record_request("pexels");
    client.search(&params).await
}

#[tauri::command]
pub async fn search_flickr(
    state: State<'_, AppState>,
    query: String,
    page: Option<u32>,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.flickr_api_key.clone()
        .ok_or("Flickr API key not configured")?;

    if !state.rate_limiter.can_request("flickr") {
        return Err("Rate limit exceeded for Flickr API".to_string());
    }

    let client = FlickrClient::new(api_key);
    let params = SearchParams {
        query,
        page: page.unwrap_or(1),
        per_page: per_page.unwrap_or(30),
        ..Default::default()
    };

    state.rate_limiter.record_request("flickr");
    client.search(&params).await
}

#[tauri::command]
pub async fn search_wikimedia(
    state: State<'_, AppState>,
    query: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    if !state.rate_limiter.can_request("wikimedia") {
        return Err("Rate limit exceeded for Wikimedia API".to_string());
    }

    let client = WikimediaClient::new();
    let params = SearchParams {
        query,
        page: 1,
        per_page: per_page.unwrap_or(30),
        ..Default::default()
    };

    state.rate_limiter.record_request("wikimedia");
    client.search(&params).await
}

#[tauri::command]
pub async fn search_wikimedia_music_artist(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    if !state.rate_limiter.can_request("wikimedia") {
        return Err("Rate limit exceeded for Wikimedia API".to_string());
    }

    let client = WikimediaClient::new();
    state.rate_limiter.record_request("wikimedia");

    // Use the enhanced music artist search with strict filtering
    // 3500x1500 minimum, landscape only, aspect ratio > 1.5
    client.search_music_artist(&artist_name, 1920, 1080, per_page.unwrap_or(50)).await
}

#[tauri::command]
pub async fn search_flickr_music_artist(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.flickr_api_key.clone()
        .ok_or("Flickr API key not configured")?;

    if !state.rate_limiter.can_request("flickr") {
        return Err("Rate limit exceeded for Flickr API".to_string());
    }

    let client = FlickrClient::new(api_key);
    state.rate_limiter.record_request("flickr");

    // Use the enhanced music artist search with groups and tags
    // 3500x1500 minimum, landscape only, aspect ratio > 1.5
    client.search_music_artist(&artist_name, 1920, 1080, per_page.unwrap_or(50)).await
}

#[tauri::command]
pub async fn search_musicbrainz(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    if !state.rate_limiter.can_request("musicbrainz") {
        return Err("Rate limit exceeded for MusicBrainz API".to_string());
    }

    let client = MusicBrainzImagesClient::new();
    state.rate_limiter.record_request("musicbrainz");

    // Search for artist images from MusicBrainz and Cover Art Archive
    // 3500x1500 minimum, landscape only, aspect ratio > 1.5
    client.search_artist_images(&artist_name, 1920, 1080, per_page.unwrap_or(30)).await
}

#[tauri::command]
pub async fn search_google_images(
    state: State<'_, AppState>,
    query: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.google_api_key.clone()
        .ok_or("Google API key not configured. Go to Settings to add your Google Custom Search API key.")?;
    let search_engine_id = config.google_search_engine_id.clone()
        .ok_or("Google Search Engine ID not configured. Go to Settings to add your Custom Search Engine ID.")?;

    if !state.rate_limiter.can_request("google") {
        return Err("Rate limit exceeded for Google API".to_string());
    }

    let client = GoogleImagesClient::new(api_key, search_engine_id);
    let params = SearchParams {
        query,
        page: 1,
        per_page: per_page.unwrap_or(10),
        min_width: 1920,
        min_height: 1080,
        orientation: Some("landscape".to_string()),
    };

    state.rate_limiter.record_request("google");
    client.search(&params).await
}

#[tauri::command]
pub async fn search_google_music_artist(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.google_api_key.clone()
        .ok_or("Google API key not configured. Go to Settings to add your Google Custom Search API key.")?;
    let search_engine_id = config.google_search_engine_id.clone()
        .ok_or("Google Search Engine ID not configured. Go to Settings to add your Custom Search Engine ID.")?;

    if !state.rate_limiter.can_request("google") {
        return Err("Rate limit exceeded for Google API".to_string());
    }

    let client = GoogleImagesClient::new(api_key, search_engine_id);
    state.rate_limiter.record_request("google");

    // Use enhanced music artist search
    // 3500x1500 minimum, landscape only, aspect ratio > 1.5
    client.search_music_artist(&artist_name, 1920, 1080, per_page.unwrap_or(20)).await
}

// ============= Fanart.tv Search Commands =============

#[tauri::command]
pub async fn search_fanart_tv(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.fanart_tv_api_key.clone()
        .ok_or("Fanart.tv API key not configured. Go to Settings to add your Fanart.tv API key.")?;

    if !state.rate_limiter.can_request("fanart_tv") {
        return Err("Rate limit exceeded for Fanart.tv API".to_string());
    }

    let client = FanartTvClient::new(api_key);
    state.rate_limiter.record_request("fanart_tv");

    client.search_artist(&artist_name, per_page.unwrap_or(30)).await
}

// ============= TheAudioDB Search Commands =============

#[tauri::command]
pub async fn search_theaudiodb(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    if !state.rate_limiter.can_request("theaudiodb") {
        return Err("Rate limit exceeded for TheAudioDB API".to_string());
    }

    let client = TheAudioDBClient::new();
    state.rate_limiter.record_request("theaudiodb");

    // Add delay to respect rate limit (1 req/sec)
    tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

    client.search_artist(&artist_name, per_page.unwrap_or(20)).await
}

// ============= Muzooka Search Commands =============

#[tauri::command]
pub async fn search_muzooka(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let api_key = config.muzooka_api_key.clone()
        .ok_or("Muzooka API key not configured. Go to Settings to add your Muzooka API key.")?;

    if !state.rate_limiter.can_request("muzooka") {
        return Err("Rate limit exceeded for Muzooka API".to_string());
    }

    let client = MuzookaClient::new(api_key);
    state.rate_limiter.record_request("muzooka");

    client.search_artist(&artist_name, per_page.unwrap_or(30)).await
}

// ============= Discogs Search Commands =============

#[tauri::command]
pub async fn search_discogs(
    state: State<'_, AppState>,
    artist_name: String,
    per_page: Option<u32>,
) -> Result<Vec<SearchResult>, String> {
    let config = state.api_config.lock().await;
    let token = config.discogs_token.clone()
        .ok_or("Discogs token not configured. Go to Settings to add your Discogs Personal Access Token.")?;

    if !state.rate_limiter.can_request("discogs") {
        return Err("Rate limit exceeded for Discogs API".to_string());
    }

    let client = DiscogsClient::new(token);
    state.rate_limiter.record_request("discogs");

    // Add delay to respect rate limit (60 req/min)
    tokio::time::sleep(tokio::time::Duration::from_millis(1000)).await;

    client.search_artist(&artist_name, per_page.unwrap_or(20)).await
}

// ============= Configure API Commands =============

#[tauri::command]
pub async fn configure_muzooka(
    state: State<'_, AppState>,
    api_key: String,
) -> Result<(), String> {
    let mut config = state.api_config.lock().await;
    config.muzooka_api_key = Some(api_key.clone());
    state.db.set_setting("muzooka_api_key", &api_key).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn configure_discogs(
    state: State<'_, AppState>,
    token: String,
) -> Result<(), String> {
    let mut config = state.api_config.lock().await;
    config.discogs_token = Some(token.clone());
    state.db.set_setting("discogs_token", &token).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub async fn search_all_sources(
    state: State<'_, AppState>,
    query: String,
) -> Result<HashMap<String, Vec<SearchResult>>, String> {
    let mut results: HashMap<String, Vec<SearchResult>> = HashMap::new();

    // Search each source
    if let Ok(unsplash_results) = search_unsplash(state.clone(), query.clone(), None, None).await {
        results.insert("unsplash".to_string(), unsplash_results);
    }

    if let Ok(pexels_results) = search_pexels(state.clone(), query.clone(), None, None).await {
        results.insert("pexels".to_string(), pexels_results);
    }

    if let Ok(flickr_results) = search_flickr(state.clone(), query.clone(), None, None).await {
        results.insert("flickr".to_string(), flickr_results);
    }

    if let Ok(wikimedia_results) = search_wikimedia(state.clone(), query.clone(), None).await {
        results.insert("wikimedia".to_string(), wikimedia_results);
    }

    // Search MusicBrainz (no API key required)
    if let Ok(musicbrainz_results) = search_musicbrainz(state.clone(), query.clone(), None).await {
        results.insert("musicbrainz".to_string(), musicbrainz_results);
    }

    // Search Google if configured
    if let Ok(google_results) = search_google_images(state.clone(), query.clone(), None).await {
        results.insert("google".to_string(), google_results);
    }

    Ok(results)
}

/// Search all sources with enhanced music artist optimization
/// Uses concert/live keywords and searches in music-specific groups/categories
#[tauri::command]
pub async fn search_all_sources_music_artist(
    state: State<'_, AppState>,
    artist_name: String,
) -> Result<HashMap<String, Vec<SearchResult>>, String> {
    let mut results: HashMap<String, Vec<SearchResult>> = HashMap::new();

    // Search standard sources (they may have some results but usually fewer for specific artists)
    if let Ok(unsplash_results) = search_unsplash(state.clone(), artist_name.clone(), None, None).await {
        results.insert("unsplash".to_string(), unsplash_results);
    }

    if let Ok(pexels_results) = search_pexels(state.clone(), artist_name.clone(), None, None).await {
        results.insert("pexels".to_string(), pexels_results);
    }

    // Use enhanced music artist search for Flickr (groups + tags)
    if let Ok(flickr_results) = search_flickr_music_artist(state.clone(), artist_name.clone(), None).await {
        results.insert("flickr".to_string(), flickr_results);
    }

    // Use enhanced music artist search for Wikimedia (categories + keywords)
    if let Ok(wikimedia_results) = search_wikimedia_music_artist(state.clone(), artist_name.clone(), None).await {
        results.insert("wikimedia".to_string(), wikimedia_results);
    }

    // Search MusicBrainz (specialized for music artists)
    if let Ok(musicbrainz_results) = search_musicbrainz(state.clone(), artist_name.clone(), None).await {
        results.insert("musicbrainz".to_string(), musicbrainz_results);
    }

    // Use enhanced music artist search for Google
    if let Ok(google_results) = search_google_music_artist(state.clone(), artist_name.clone(), None).await {
        results.insert("google".to_string(), google_results);
    }

    // Search Fanart.tv (specialized for artist artwork)
    if let Ok(fanart_results) = search_fanart_tv(state.clone(), artist_name.clone(), None).await {
        results.insert("fanart_tv".to_string(), fanart_results);
    }

    // Search TheAudioDB (free API, good coverage)
    if let Ok(tadb_results) = search_theaudiodb(state.clone(), artist_name.clone(), None).await {
        results.insert("theaudiodb".to_string(), tadb_results);
    }

    // Search Muzooka (high-quality artist photos, face-centered)
    if let Ok(muzooka_results) = search_muzooka(state.clone(), artist_name.clone(), None).await {
        results.insert("muzooka".to_string(), muzooka_results);
    }

    // Search Discogs (comprehensive music database)
    if let Ok(discogs_results) = search_discogs(state.clone(), artist_name.clone(), None).await {
        results.insert("discogs".to_string(), discogs_results);
    }

    Ok(results)
}

#[tauri::command]
pub async fn download_search_result(
    state: State<'_, AppState>,
    artist_id: i64,
    artist_slug: String,
    result: SearchResult,
) -> Result<i64, String> {
    // Check if image already exists
    if state.db.image_exists_by_source(&result.source, &result.source_id).map_err(|e| e.to_string())? {
        return Err("Image already exists in database".to_string());
    }

    // Generate filename - extract extension more robustly
    let extension = result.download_url
        .split('?')  // Remove query params first
        .next()
        .unwrap_or(&result.download_url)
        .split('.')
        .last()
        .and_then(|ext| {
            // Only accept valid image extensions
            let ext_lower = ext.to_lowercase();
            if ["jpg", "jpeg", "png", "webp", "gif", "bmp", "tiff"].contains(&ext_lower.as_str()) {
                Some(ext_lower)
            } else {
                None
            }
        })
        .unwrap_or_else(|| "jpg".to_string());
    let filename = format!("{}.{}", uuid::Uuid::new_v4(), extension);

    // Download to staging directory
    let staging_dir = ImageProcessor::get_artist_staging_dir(&artist_slug);
    std::fs::create_dir_all(&staging_dir).map_err(|e| e.to_string())?;
    let dest_path = staging_dir.join(&filename);

    // Download based on source - set proper headers for each source
    let client = reqwest::Client::builder()
        .user_agent("MusicArtistCurator/1.0 (https://github.com/music-artist-curator; contact@example.com) reqwest/0.11")
        .build()
        .map_err(|e| format!("Failed to create client: {}", e))?;

    // Log download URL for debugging
    log::info!("Downloading from {}: {}", result.source, result.download_url);

    // Rate limit Wikimedia downloads
    if result.source == "wikimedia" || result.download_url.contains("upload.wikimedia.org") {
        if !state.rate_limiter.can_request("wikimedia_download") {
            return Err("Wikimedia rate limit: please wait a few seconds before downloading more images".to_string());
        }
        state.rate_limiter.record_request("wikimedia_download");

        // Add delay to avoid 429 errors
        tokio::time::sleep(tokio::time::Duration::from_millis(2000)).await;
    }

    // For Wikimedia, use a more browser-like client
    let response = if result.source == "wikimedia" || result.download_url.contains("upload.wikimedia.org") {
        let wiki_client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36")
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()
            .map_err(|e| format!("Failed to create client: {}", e))?;

        wiki_client
            .get(&result.download_url)
            .header("Accept", "image/webp,image/apng,image/*,*/*;q=0.8")
            .header("Accept-Language", "en-US,en;q=0.9")
            .header("Referer", "https://commons.wikimedia.org/")
            .send()
            .await
            .map_err(|e| format!("Download failed: {}", e))?
    } else {
        client.get(&result.download_url)
            .send()
            .await
            .map_err(|e| format!("Download failed: {}", e))?
    };

    // Log response status
    log::info!("Download response status: {}", response.status());

    if !response.status().is_success() {
        if response.status().as_u16() == 429 {
            return Err("Rate limited by server. Please wait 30 seconds and try again.".to_string());
        }
        return Err(format!("Download failed with status: {}", response.status()));
    }

    let bytes = response.bytes().await
        .map_err(|e| format!("Failed to read response: {}", e))?;

    // Verify we got actual image data (not an error page)
    if bytes.len() < 1000 {
        return Err(format!("Downloaded file too small ({} bytes), likely an error", bytes.len()));
    }

    std::fs::write(&dest_path, &bytes).map_err(|e| e.to_string())?;

    // Generate thumbnail
    let thumb_dir = ImageProcessor::get_artist_thumbnails_dir(&artist_slug);
    std::fs::create_dir_all(&thumb_dir).map_err(|e| e.to_string())?;
    let thumb_path = thumb_dir.join(&filename);
    ImageProcessor::generate_thumbnail(&dest_path, &thumb_path, 640, 480)?;

    // Create database entry
    let image_id = state.db.create_image(
        artist_id,
        &filename,
        &result.source,
        result.width as i32,
        result.height as i32,
        Some(&result.source_id),
        Some(&result.source_url),
        result.photographer_name.as_deref(),
        result.photographer_url.as_deref(),
        Some(&result.license_type),
        Some(dest_path.to_str().unwrap_or("")),
    ).map_err(|e| e.to_string())?;

    // Update thumbnail path
    state.db.update_image_paths(
        image_id,
        None,
        None,
        Some(thumb_path.to_str().unwrap_or("")),
    ).map_err(|e| e.to_string())?;

    Ok(image_id)
}

#[tauri::command]
pub fn get_rate_limit_status(state: State<'_, AppState>) -> HashMap<String, (u32, u32)> {
    state.rate_limiter.get_status()
}

// ============= Settings Commands =============

#[tauri::command]
pub fn get_setting(state: State<'_, AppState>, key: String) -> Result<Option<String>, String> {
    state.db.get_setting(&key).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_setting(state: State<'_, AppState>, key: String, value: String) -> Result<(), String> {
    state.db.set_setting(&key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_all_settings(state: State<'_, AppState>) -> Result<Vec<Settings>, String> {
    state.db.get_all_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn configure_api_keys(
    state: State<'_, AppState>,
    unsplash_key: Option<String>,
    pexels_key: Option<String>,
    flickr_key: Option<String>,
) -> Result<(), String> {
    let mut config = state.api_config.lock().await;

    if let Some(key) = unsplash_key {
        config.unsplash_access_key = Some(key.clone());
        state.db.set_setting("unsplash_access_key", &key).map_err(|e| e.to_string())?;
    }

    if let Some(key) = pexels_key {
        config.pexels_api_key = Some(key.clone());
        state.db.set_setting("pexels_api_key", &key).map_err(|e| e.to_string())?;
    }

    if let Some(key) = flickr_key {
        config.flickr_api_key = Some(key.clone());
        state.db.set_setting("flickr_api_key", &key).map_err(|e| e.to_string())?;
    }

    Ok(())
}

#[tauri::command]
pub async fn configure_fanart_tv(
    state: State<'_, AppState>,
    api_key: String,
) -> Result<(), String> {
    let mut config = state.api_config.lock().await;

    config.fanart_tv_api_key = Some(api_key.clone());
    state.db.set_setting("fanart_tv_api_key", &api_key).map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn configure_google_api(
    state: State<'_, AppState>,
    api_key: String,
    search_engine_id: String,
) -> Result<(), String> {
    let mut config = state.api_config.lock().await;

    config.google_api_key = Some(api_key.clone());
    config.google_search_engine_id = Some(search_engine_id.clone());

    state.db.set_setting("google_api_key", &api_key).map_err(|e| e.to_string())?;
    state.db.set_setting("google_search_engine_id", &search_engine_id).map_err(|e| e.to_string())?;

    // Skip validation - just save the credentials
    // User can test by searching directly

    Ok(())
}

// ============= R2 Sync Commands =============

#[tauri::command]
pub async fn configure_r2(
    state: State<'_, AppState>,
    account_id: String,
    access_key_id: String,
    secret_access_key: String,
    bucket_name: String,
) -> Result<(), String> {
    // Save to settings
    state.db.set_setting("r2_account_id", &account_id).map_err(|e| e.to_string())?;
    state.db.set_setting("r2_access_key_id", &access_key_id).map_err(|e| e.to_string())?;
    state.db.set_setting("r2_secret_access_key", &secret_access_key).map_err(|e| e.to_string())?;
    state.db.set_setting("r2_bucket_name", &bucket_name).map_err(|e| e.to_string())?;

    // Create R2 client
    let config = R2Config {
        account_id,
        access_key_id,
        secret_access_key,
        bucket_name,
    };

    let client = R2Client::new(config).await?;
    let mut r2 = state.r2_client.lock().await;
    *r2 = Some(client);

    Ok(())
}

#[tauri::command]
pub async fn sync_artist_to_r2(
    state: State<'_, AppState>,
    artist_id: i64,
) -> Result<u32, String> {
    // Get artist
    let artist = state.db.get_artist(artist_id).map_err(|e| e.to_string())?
        .ok_or("Artist not found")?;

    // Get approved images
    let images = state.db.get_approved_images(artist_id).map_err(|e| e.to_string())?;

    if images.is_empty() {
        return Err("No approved images to sync".to_string());
    }

    // Get R2 client
    let r2_guard = state.r2_client.lock().await;
    let r2 = r2_guard.as_ref().ok_or("R2 not configured")?;

    let mut uploaded_count = 0;
    let mut manifest_images: Vec<ManifestImage> = Vec::new();

    for image in &images {
        if image.status == "uploaded" {
            // Already uploaded, just add to manifest
            if let Some(remote_path) = &image.remote_path {
                manifest_images.push(ManifestImage {
                    filename: image.filename.clone(),
                    path: remote_path.clone(),
                    width: image.width as u32,
                    height: image.height as u32,
                    source: image.source.clone(),
                    license: image.license_type.clone().unwrap_or_default(),
                    photographer: image.photographer_name.clone(),
                });
            }
            continue;
        }

        if let Some(local_path) = &image.local_path {
            let remote_key = format!("artists/{}/images/{}", artist.slug, image.filename);

            // Upload file
            r2.upload_file(&PathBuf::from(local_path), &remote_key, Some("image/jpeg")).await?;

            // Update database
            state.db.update_image_status(image.id, "uploaded").map_err(|e| e.to_string())?;
            state.db.update_image_paths(image.id, None, Some(&remote_key), None).map_err(|e| e.to_string())?;

            manifest_images.push(ManifestImage {
                filename: image.filename.clone(),
                path: remote_key,
                width: image.width as u32,
                height: image.height as u32,
                source: image.source.clone(),
                license: image.license_type.clone().unwrap_or_default(),
                photographer: image.photographer_name.clone(),
            });

            uploaded_count += 1;
        }
    }

    // Generate and upload manifest
    let manifest = generate_manifest(&artist.name, &artist.slug, manifest_images.clone());
    let manifest_json = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    let manifest_key = format!("artists/{}/manifest.json", artist.slug);
    r2.upload_json(&manifest_json, &manifest_key).await?;

    // Generate and upload credits
    let credits = generate_credits(&artist.name, &manifest_images);
    let credits_key = format!("artists/{}/credits.txt", artist.slug);
    r2.upload_text(&credits, &credits_key).await?;

    // Update artist status
    state.db.update_artist_status(artist_id, "completed").map_err(|e| e.to_string())?;

    Ok(uploaded_count)
}

#[tauri::command]
pub async fn check_r2_connection(state: State<'_, AppState>) -> Result<bool, String> {
    let r2_guard = state.r2_client.lock().await;
    match r2_guard.as_ref() {
        Some(r2) => {
            // Try to list files to verify connection
            match r2.list_files("").await {
                Ok(_) => {
                    log::info!("R2 connection successful");
                    Ok(true)
                }
                Err(e) => {
                    log::error!("R2 connection failed: {}", e);
                    Err(format!("R2 connection failed: {}", e))
                }
            }
        }
        None => {
            log::warn!("R2 client not configured");
            Ok(false)
        }
    }
}

// ============= Artist Seeding Commands =============

#[derive(Debug, Serialize, Deserialize)]
pub struct SeedProgress {
    pub seeded: u32,
    pub total: u32,
    pub current_artist: String,
}

#[tauri::command]
pub async fn seed_artists_from_lastfm(
    state: State<'_, AppState>,
    lastfm_api_key: String,
    target_count: u32,
) -> Result<u32, String> {
    let seeder = ArtistSeeder::new(Some(lastfm_api_key));

    let artists = seeder.seed_artists(target_count).await?;

    let mut added = 0;
    for artist in artists {
        // Check if artist already exists
        if let Ok(Some(_)) = state.db.get_artist_by_slug(&slug::slugify(&artist.name)) {
            continue;
        }

        // Create the artist
        match state.db.create_artist(
            &artist.name,
            None, // Spotify ID - would need separate enrichment
            artist.musicbrainz_id.as_deref(),
            artist.popularity_score,
        ) {
            Ok(_) => added += 1,
            Err(e) => {
                log::error!("Failed to add artist {}: {}", artist.name, e);
            }
        }
    }

    Ok(added)
}

#[tauri::command]
pub async fn enrich_artist_with_musicbrainz(
    state: State<'_, AppState>,
    artist_id: i64,
) -> Result<Option<String>, String> {
    let artist = state.db.get_artist(artist_id).map_err(|e| e.to_string())?
        .ok_or("Artist not found")?;

    if artist.musicbrainz_id.is_some() {
        return Ok(artist.musicbrainz_id);
    }

    let seeder = ArtistSeeder::new(None);
    let mbid = seeder.enrich_artist(&artist.name).await?;

    if let Some(ref id) = mbid {
        // Update the artist in database
        // Note: Would need to add update_artist_musicbrainz_id method to Database
        state.db.set_setting(&format!("artist_{}_mbid", artist_id), id)
            .map_err(|e| e.to_string())?;
    }

    Ok(mbid)
}

// ============= Artist Lookup Commands =============

#[derive(Debug, Serialize, Deserialize)]
pub struct ArtistLookupResult {
    pub spotify_id: Option<String>,
    pub spotify_name: Option<String>,
    pub spotify_popularity: Option<u32>,
    pub spotify_followers: Option<u32>,
    pub spotify_image_url: Option<String>,
    pub musicbrainz_id: Option<String>,
    pub musicbrainz_name: Option<String>,
}

#[tauri::command]
pub async fn lookup_artist(
    state: State<'_, AppState>,
    name: String,
) -> Result<ArtistLookupResult, String> {
    let mut result = ArtistLookupResult {
        spotify_id: None,
        spotify_name: None,
        spotify_popularity: None,
        spotify_followers: None,
        spotify_image_url: None,
        musicbrainz_id: None,
        musicbrainz_name: None,
    };

    // Get Spotify credentials from settings
    let spotify_client_id = state.db.get_setting("spotify_client_id").ok().flatten();
    let spotify_client_secret = state.db.get_setting("spotify_client_secret").ok().flatten();

    // Search Spotify if credentials are available
    if let (Some(client_id), Some(client_secret)) = (spotify_client_id, spotify_client_secret) {
        let mut spotify = SpotifyClient::new(client_id, client_secret);
        match spotify.search_artist(&name).await {
            Ok(Some(artist)) => {
                result.spotify_id = Some(artist.id);
                result.spotify_name = Some(artist.name);
                result.spotify_popularity = Some(artist.popularity);
                result.spotify_followers = Some(artist.followers);
                result.spotify_image_url = artist.image_url;
            }
            Ok(None) => log::info!("No Spotify result for {}", name),
            Err(e) => log::error!("Spotify search failed: {}", e),
        }
    }

    // Search MusicBrainz (no credentials needed)
    let mb_client = MusicBrainzClient::new();
    match mb_client.search_artist(&name).await {
        Ok(Some(artist)) => {
            result.musicbrainz_id = artist.musicbrainz_id;
            result.musicbrainz_name = Some(artist.name);
        }
        Ok(None) => log::info!("No MusicBrainz result for {}", name),
        Err(e) => log::error!("MusicBrainz search failed: {}", e),
    }

    Ok(result)
}

#[tauri::command]
pub async fn configure_spotify(
    state: State<'_, AppState>,
    client_id: String,
    client_secret: String,
) -> Result<(), String> {
    state.db.set_setting("spotify_client_id", &client_id).map_err(|e| e.to_string())?;
    state.db.set_setting("spotify_client_secret", &client_secret).map_err(|e| e.to_string())?;
    Ok(())
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TopArtistInfo {
    pub name: String,
    pub spotify_id: Option<String>,
    pub popularity: u32,
    pub followers: u32,
    pub image_url: Option<String>,
}

#[tauri::command]
pub async fn get_top_uncurated_artists(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<TopArtistInfo>, String> {
    let limit = limit.unwrap_or(50);

    // Get Spotify credentials
    let spotify_client_id = state.db.get_setting("spotify_client_id")
        .map_err(|e| e.to_string())?
        .ok_or("Spotify client ID not configured. Go to Settings to add Spotify API credentials.")?;
    let spotify_client_secret = state.db.get_setting("spotify_client_secret")
        .map_err(|e| e.to_string())?
        .ok_or("Spotify client secret not configured. Go to Settings to add Spotify API credentials.")?;

    let mut spotify = SpotifyClient::new(spotify_client_id, spotify_client_secret);

    // Get existing artist slugs to filter out
    let existing_artists = state.db.list_artists(None, 10000, 0)
        .map_err(|e| e.to_string())?;
    let existing_slugs: std::collections::HashSet<String> = existing_artists
        .iter()
        .map(|a| a.slug.clone())
        .collect();

    let mut top_artists: Vec<TopArtistInfo> = Vec::new();
    let mut offset = 0;
    let batch_size = 50;

    // Keep fetching until we have enough uncurated artists
    while top_artists.len() < limit as usize && offset < 500 {
        match spotify.get_top_artists(batch_size, offset).await {
            Ok(artists) => {
                for artist in artists {
                    let slug = slug::slugify(&artist.name);
                    if !existing_slugs.contains(&slug) {
                        top_artists.push(TopArtistInfo {
                            name: artist.name,
                            spotify_id: Some(artist.id),
                            popularity: artist.popularity,
                            followers: artist.followers,
                            image_url: artist.image_url,
                        });

                        if top_artists.len() >= limit as usize {
                            break;
                        }
                    }
                }
                offset += batch_size;
            }
            Err(e) => {
                log::error!("Failed to fetch top artists: {}", e);
                break;
            }
        }

        // Rate limiting
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    // Sort by popularity (most popular first)
    top_artists.sort_by(|a, b| b.popularity.cmp(&a.popularity));

    Ok(top_artists)
}

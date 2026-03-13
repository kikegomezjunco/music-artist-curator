mod api;
mod commands;
mod db;
mod processors;
mod sync;

use commands::AppState;
use db::Database;
use api::rate_limiter::RateLimiter;
use api::ApiConfig;
use processors::ImageProcessor;
use std::sync::Arc;
use tokio::sync::Mutex;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize directories
    if let Err(e) = ImageProcessor::init_directories() {
        eprintln!("Failed to initialize directories: {}", e);
    }

    // Initialize database
    let db_path = ImageProcessor::get_database_dir().join("curator.db");
    let db = Database::new(db_path).expect("Failed to initialize database");

    // Load API config from database
    let mut api_config = ApiConfig::new();
    if let Ok(Some(key)) = db.get_setting("unsplash_access_key") {
        api_config.unsplash_access_key = Some(key);
    }
    if let Ok(Some(key)) = db.get_setting("pexels_api_key") {
        api_config.pexels_api_key = Some(key);
    }
    if let Ok(Some(key)) = db.get_setting("flickr_api_key") {
        api_config.flickr_api_key = Some(key);
    }
    if let Ok(Some(key)) = db.get_setting("google_api_key") {
        api_config.google_api_key = Some(key);
    }
    if let Ok(Some(cx)) = db.get_setting("google_search_engine_id") {
        api_config.google_search_engine_id = Some(cx);
    }
    if let Ok(Some(key)) = db.get_setting("fanart_tv_api_key") {
        api_config.fanart_tv_api_key = Some(key);
    }
    if let Ok(Some(key)) = db.get_setting("muzooka_api_key") {
        api_config.muzooka_api_key = Some(key);
    }
    if let Ok(Some(token)) = db.get_setting("discogs_token") {
        api_config.discogs_token = Some(token);
    }

    let state = AppState {
        db,
        rate_limiter: RateLimiter::new(),
        api_config: Mutex::new(api_config),
        r2_client: Mutex::new(None),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            // Artist commands
            commands::create_artist,
            commands::get_artist,
            commands::get_artist_by_slug,
            commands::list_artists,
            commands::search_artists,
            commands::update_artist_status,
            commands::get_artist_stats,
            commands::get_dashboard_stats,
            // Image commands
            commands::create_image,
            commands::get_image,
            commands::get_candidate_images,
            commands::get_approved_images,
            commands::approve_image,
            commands::reject_image,
            commands::delete_image,
            // Image processing commands
            commands::validate_image,
            commands::extract_metadata,
            commands::generate_thumbnail,
            commands::init_directories,
            commands::get_base_dir,
            commands::get_artist_staging_dir,
            commands::get_artist_curated_dir,
            // Import commands
            commands::import_image_from_path,
            commands::import_image_from_url,
            // API search commands
            commands::search_unsplash,
            commands::search_pexels,
            commands::search_flickr,
            commands::search_wikimedia,
            commands::search_wikimedia_music_artist,
            commands::search_flickr_music_artist,
            commands::search_musicbrainz,
            commands::search_google_images,
            commands::search_google_music_artist,
            commands::search_fanart_tv,
            commands::search_theaudiodb,
            commands::search_muzooka,
            commands::search_discogs,
            commands::search_all_sources,
            commands::search_all_sources_music_artist,
            commands::download_search_result,
            commands::get_rate_limit_status,
            // Settings commands
            commands::get_setting,
            commands::set_setting,
            commands::get_all_settings,
            commands::configure_api_keys,
            commands::configure_google_api,
            commands::configure_fanart_tv,
            commands::configure_muzooka,
            commands::configure_discogs,
            // R2 sync commands
            commands::configure_r2,
            commands::sync_artist_to_r2,
            commands::check_r2_connection,
            // Artist seeding commands
            commands::seed_artists_from_lastfm,
            commands::enrich_artist_with_musicbrainz,
            // Artist lookup commands
            commands::lookup_artist,
            commands::configure_spotify,
            commands::get_top_uncurated_artists,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

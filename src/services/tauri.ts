import { invoke } from '@tauri-apps/api/core';
import type {
  Artist,
  ArtistStats,
  DashboardStats,
  Image,
  ImageMetadata,
  SearchResult,
  Settings,
  ValidationResult,
  RateLimitStatus,
} from '../types';

// ============= Artist Commands =============

export async function createArtist(
  name: string,
  spotifyId?: string,
  musicbrainzId?: string,
  popularityScore?: number
): Promise<number> {
  return invoke('create_artist', {
    name,
    spotifyId,
    musicbrainzId,
    popularityScore,
  });
}

export async function getArtist(id: number): Promise<Artist | null> {
  return invoke('get_artist', { id });
}

export async function getArtistBySlug(slug: string): Promise<Artist | null> {
  return invoke('get_artist_by_slug', { slug });
}

export async function listArtists(
  statusFilter?: string,
  limit?: number,
  offset?: number
): Promise<Artist[]> {
  return invoke('list_artists', { statusFilter, limit, offset });
}

export async function searchArtists(
  query: string,
  limit?: number
): Promise<Artist[]> {
  return invoke('search_artists', { query, limit });
}

export async function updateArtistStatus(
  id: number,
  status: string
): Promise<void> {
  return invoke('update_artist_status', { id, status });
}

export async function getArtistStats(artistId: number): Promise<ArtistStats> {
  return invoke('get_artist_stats', { artistId });
}

export async function getDashboardStats(): Promise<DashboardStats> {
  return invoke('get_dashboard_stats');
}

// ============= Image Commands =============

export async function createImage(params: {
  artistId: number;
  filename: string;
  source: string;
  width: number;
  height: number;
  sourceId?: string;
  sourceUrl?: string;
  photographerName?: string;
  photographerUrl?: string;
  licenseType?: string;
  localPath?: string;
}): Promise<number> {
  return invoke('create_image', params);
}

export async function getImage(id: number): Promise<Image | null> {
  return invoke('get_image', { id });
}

export async function getCandidateImages(
  artistId: number,
  limit?: number
): Promise<Image[]> {
  return invoke('get_candidate_images', { artistId, limit });
}

export async function getApprovedImages(artistId: number): Promise<Image[]> {
  return invoke('get_approved_images', { artistId });
}

export async function approveImage(
  id: number,
  artistSlug: string
): Promise<void> {
  return invoke('approve_image', { id, artistSlug });
}

export async function rejectImage(id: number): Promise<void> {
  return invoke('reject_image', { id });
}

export async function deleteImage(id: number): Promise<void> {
  return invoke('delete_image', { id });
}

// ============= Image Processing Commands =============

export async function validateImage(
  path: string,
  minWidth?: number,
  minHeight?: number,
  requireLandscape?: boolean
): Promise<ValidationResult> {
  return invoke('validate_image', { path, minWidth, minHeight, requireLandscape });
}

export async function extractMetadata(path: string): Promise<ImageMetadata> {
  return invoke('extract_metadata', { path });
}

export async function generateThumbnail(
  sourcePath: string,
  destPath: string,
  maxWidth?: number,
  maxHeight?: number
): Promise<void> {
  return invoke('generate_thumbnail', { sourcePath, destPath, maxWidth, maxHeight });
}

export async function initDirectories(): Promise<void> {
  return invoke('init_directories');
}

export async function getBaseDir(): Promise<string> {
  return invoke('get_base_dir');
}

export async function getArtistStagingDir(artistSlug: string): Promise<string> {
  return invoke('get_artist_staging_dir', { artistSlug });
}

export async function getArtistCuratedDir(artistSlug: string): Promise<string> {
  return invoke('get_artist_curated_dir', { artistSlug });
}

// ============= Import Commands =============

export async function importImageFromPath(
  artistId: number,
  artistSlug: string,
  sourcePath: string
): Promise<number> {
  return invoke('import_image_from_path', { artistId, artistSlug, sourcePath });
}

export async function importImageFromUrl(
  artistId: number,
  artistSlug: string,
  url: string,
  sourceUrl?: string,
  photographerName?: string,
  licenseType?: string
): Promise<number> {
  return invoke('import_image_from_url', {
    artistId,
    artistSlug,
    url,
    sourceUrl,
    photographerName,
    licenseType,
  });
}

// ============= API Search Commands =============

export async function searchUnsplash(
  query: string,
  page?: number,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_unsplash', { query, page, perPage });
}

export async function searchPexels(
  query: string,
  page?: number,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_pexels', { query, page, perPage });
}

export async function searchFlickr(
  query: string,
  page?: number,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_flickr', { query, page, perPage });
}

export async function searchWikimedia(
  query: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_wikimedia', { query, perPage });
}

export async function searchWikimediaMusicArtist(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_wikimedia_music_artist', { artistName, perPage });
}

export async function searchFlickrMusicArtist(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_flickr_music_artist', { artistName, perPage });
}

export async function searchMusicbrainz(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_musicbrainz', { artistName, perPage });
}

export async function searchGoogleImages(
  query: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_google_images', { query, perPage });
}

export async function searchGoogleMusicArtist(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_google_music_artist', { artistName, perPage });
}

export async function searchFanartTv(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_fanart_tv', { artistName, perPage });
}

export async function searchTheAudioDB(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_theaudiodb', { artistName, perPage });
}

export async function searchMuzooka(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_muzooka', { artistName, perPage });
}

export async function searchDiscogs(
  artistName: string,
  perPage?: number
): Promise<SearchResult[]> {
  return invoke('search_discogs', { artistName, perPage });
}

export async function searchAllSources(
  query: string
): Promise<Record<string, SearchResult[]>> {
  return invoke('search_all_sources', { query });
}

export async function searchAllSourcesMusicArtist(
  artistName: string
): Promise<Record<string, SearchResult[]>> {
  return invoke('search_all_sources_music_artist', { artistName });
}

export async function downloadSearchResult(
  artistId: number,
  artistSlug: string,
  result: SearchResult
): Promise<number> {
  return invoke('download_search_result', { artistId, artistSlug, result });
}

export async function getRateLimitStatus(): Promise<RateLimitStatus> {
  return invoke('get_rate_limit_status');
}

// ============= Settings Commands =============

export async function getSetting(key: string): Promise<string | null> {
  return invoke('get_setting', { key });
}

export async function setSetting(key: string, value: string): Promise<void> {
  return invoke('set_setting', { key, value });
}

export async function getAllSettings(): Promise<Settings[]> {
  return invoke('get_all_settings');
}

export async function configureApiKeys(
  unsplashKey?: string,
  pexelsKey?: string,
  flickrKey?: string
): Promise<void> {
  return invoke('configure_api_keys', {
    unsplashKey,
    pexelsKey,
    flickrKey,
  });
}

export async function configureGoogleApi(
  apiKey: string,
  searchEngineId: string
): Promise<void> {
  return invoke('configure_google_api', {
    apiKey,
    searchEngineId,
  });
}

export async function configureFanartTv(apiKey: string): Promise<void> {
  return invoke('configure_fanart_tv', { apiKey });
}

export async function configureMuzooka(apiKey: string): Promise<void> {
  return invoke('configure_muzooka', { apiKey });
}

export async function configureDiscogs(token: string): Promise<void> {
  return invoke('configure_discogs', { token });
}

// ============= R2 Sync Commands =============

export async function configureR2(
  accountId: string,
  accessKeyId: string,
  secretAccessKey: string,
  bucketName: string
): Promise<void> {
  return invoke('configure_r2', {
    accountId,
    accessKeyId,
    secretAccessKey,
    bucketName,
  });
}

export async function syncArtistToR2(artistId: number): Promise<number> {
  return invoke('sync_artist_to_r2', { artistId });
}

export async function checkR2Connection(): Promise<boolean> {
  return invoke('check_r2_connection');
}

// ============= Artist Seeding Commands =============

export async function seedArtistsFromLastFm(
  lastfmApiKey: string,
  targetCount: number
): Promise<number> {
  return invoke('seed_artists_from_lastfm', { lastfmApiKey, targetCount });
}

export async function enrichArtistWithMusicbrainz(
  artistId: number
): Promise<string | null> {
  return invoke('enrich_artist_with_musicbrainz', { artistId });
}

// ============= Artist Lookup Commands =============

export interface ArtistLookupResult {
  spotify_id: string | null;
  spotify_name: string | null;
  spotify_popularity: number | null;
  spotify_followers: number | null;
  spotify_image_url: string | null;
  musicbrainz_id: string | null;
  musicbrainz_name: string | null;
}

export async function lookupArtist(name: string): Promise<ArtistLookupResult> {
  return invoke('lookup_artist', { name });
}

export async function configureSpotify(
  clientId: string,
  clientSecret: string
): Promise<void> {
  return invoke('configure_spotify', { clientId, clientSecret });
}

export interface TopArtistInfo {
  name: string;
  spotify_id: string | null;
  popularity: number;
  followers: number;
  image_url: string | null;
}

export async function getTopUncuratedArtists(
  limit?: number
): Promise<TopArtistInfo[]> {
  return invoke('get_top_uncurated_artists', { limit });
}

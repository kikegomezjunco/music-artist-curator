export interface Artist {
  id: number;
  name: string;
  slug: string;
  spotify_id: string | null;
  musicbrainz_id: string | null;
  popularity_score: number;
  status: 'pending' | 'in_progress' | 'completed' | 'needs_more';
  target_images: number;
  created_at: string;
  updated_at: string;
}

export interface Image {
  id: number;
  artist_id: number;
  filename: string;
  source: 'unsplash' | 'pexels' | 'flickr' | 'wikimedia' | 'musicbrainz' | 'google' | 'fanart.tv' | 'theaudiodb' | 'manual' | 'manual_url';
  source_id: string | null;
  source_url: string | null;
  status: 'candidate' | 'approved' | 'rejected' | 'uploaded';
  width: number;
  height: number;
  file_size: number | null;
  photographer_name: string | null;
  photographer_url: string | null;
  license_type: string | null;
  local_path: string | null;
  remote_path: string | null;
  thumbnail_path: string | null;
  exif_data: string | null;
  created_at: string;
  updated_at: string;
}

export interface ArtistStats {
  total_candidates: number;
  approved: number;
  rejected: number;
  uploaded: number;
}

export interface DashboardStats {
  total_artists: number;
  pending: number;
  in_progress: number;
  completed: number;
  needs_more: number;
  total_images: number;
  approved_images: number;
}

export interface SearchResult {
  source: string;
  source_id: string;
  source_url: string;
  download_url: string;
  thumbnail_url: string;
  width: number;
  height: number;
  photographer_name: string | null;
  photographer_url: string | null;
  license_type: string;
  description: string | null;
}

export interface ImageMetadata {
  width: number;
  height: number;
  format: string;
  file_size: number;
  aspect_ratio: number;
  megapixels: number;
  exif: ExifData | null;
}

export interface ExifData {
  camera_make: string | null;
  camera_model: string | null;
  lens_model: string | null;
  focal_length: string | null;
  aperture: string | null;
  shutter_speed: string | null;
  iso: string | null;
  date_taken: string | null;
  copyright: string | null;
  artist: string | null;
}

export interface ValidationResult {
  valid: boolean;
  errors: string[];
  warnings: string[];
}

export interface Settings {
  key: string;
  value: string;
}

export interface RateLimitStatus {
  [key: string]: [number, number]; // [remaining, total]
}

use image::{GenericImageView, ImageFormat, DynamicImage};
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use exif::{In, Reader, Tag};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImageMetadata {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub file_size: u64,
    pub aspect_ratio: f32,
    pub megapixels: f32,
    pub exif: Option<ExifData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifData {
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub focal_length: Option<String>,
    pub aperture: Option<String>,
    pub shutter_speed: Option<String>,
    pub iso: Option<String>,
    pub date_taken: Option<String>,
    pub copyright: Option<String>,
    pub artist: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub struct ImageProcessor;

impl ImageProcessor {
    /// Validate an image for curation (4K+, landscape, etc.)
    pub fn validate_image(path: &Path, min_width: u32, min_height: u32, require_landscape: bool) -> ValidationResult {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();

        // Check if file exists
        if !path.exists() {
            return ValidationResult {
                valid: false,
                errors: vec!["File does not exist".to_string()],
                warnings: vec![],
            };
        }

        // Try to read the image
        let img = match image::open(path) {
            Ok(img) => img,
            Err(e) => {
                return ValidationResult {
                    valid: false,
                    errors: vec![format!("Failed to read image: {}", e)],
                    warnings: vec![],
                };
            }
        };

        let (width, height) = img.dimensions();

        // Check minimum resolution
        if width < min_width || height < min_height {
            errors.push(format!(
                "Resolution too low: {}x{} (minimum: {}x{})",
                width, height, min_width, min_height
            ));
        }

        // Check aspect ratio (landscape)
        if require_landscape && width <= height {
            errors.push(format!(
                "Image is not landscape: {}x{} (aspect ratio: {:.2})",
                width, height, width as f32 / height as f32
            ));
        }

        // Check aspect ratio is reasonable (not too extreme)
        let aspect_ratio = width as f32 / height as f32;
        if aspect_ratio > 3.0 {
            warnings.push(format!("Very wide aspect ratio: {:.2}", aspect_ratio));
        }
        if aspect_ratio < 1.2 && require_landscape {
            warnings.push(format!("Nearly square aspect ratio: {:.2}", aspect_ratio));
        }

        // Check file size
        if let Ok(metadata) = fs::metadata(path) {
            let size_mb = metadata.len() as f64 / (1024.0 * 1024.0);
            if size_mb < 0.5 {
                warnings.push(format!("Small file size: {:.2} MB (may be compressed)", size_mb));
            }
        }

        ValidationResult {
            valid: errors.is_empty(),
            errors,
            warnings,
        }
    }

    /// Extract metadata from an image
    pub fn extract_metadata(path: &Path) -> Result<ImageMetadata, String> {
        // Get file size
        let file_size = fs::metadata(path)
            .map_err(|e| format!("Failed to get file metadata: {}", e))?
            .len();

        // Open image
        let img = image::open(path)
            .map_err(|e| format!("Failed to open image: {}", e))?;

        let (width, height) = img.dimensions();
        let aspect_ratio = width as f32 / height as f32;
        let megapixels = (width as f32 * height as f32) / 1_000_000.0;

        // Determine format
        let format = match image::ImageFormat::from_path(path) {
            Ok(f) => format!("{:?}", f),
            Err(_) => "Unknown".to_string(),
        };

        // Extract EXIF data
        let exif = Self::extract_exif(path).ok();

        Ok(ImageMetadata {
            width,
            height,
            format,
            file_size,
            aspect_ratio,
            megapixels,
            exif,
        })
    }

    /// Extract EXIF data from an image
    pub fn extract_exif(path: &Path) -> Result<ExifData, String> {
        let file = File::open(path)
            .map_err(|e| format!("Failed to open file: {}", e))?;

        let mut bufreader = BufReader::new(&file);
        let exif_reader = Reader::new()
            .read_from_container(&mut bufreader)
            .map_err(|e| format!("Failed to read EXIF: {}", e))?;

        let get_field = |tag: Tag| -> Option<String> {
            exif_reader.get_field(tag, In::PRIMARY)
                .map(|f| f.display_value().with_unit(&exif_reader).to_string())
        };

        Ok(ExifData {
            camera_make: get_field(Tag::Make),
            camera_model: get_field(Tag::Model),
            lens_model: get_field(Tag::LensModel),
            focal_length: get_field(Tag::FocalLength),
            aperture: get_field(Tag::FNumber),
            shutter_speed: get_field(Tag::ExposureTime),
            iso: get_field(Tag::PhotographicSensitivity),
            date_taken: get_field(Tag::DateTimeOriginal),
            copyright: get_field(Tag::Copyright),
            artist: get_field(Tag::Artist),
        })
    }

    /// Generate a thumbnail for an image
    pub fn generate_thumbnail(source_path: &Path, dest_path: &Path, max_width: u32, max_height: u32) -> Result<(), String> {
        let img = image::open(source_path)
            .map_err(|e| format!("Failed to open image: {}", e))?;

        let thumbnail = img.thumbnail(max_width, max_height);

        // Ensure parent directory exists
        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        thumbnail.save(dest_path)
            .map_err(|e| format!("Failed to save thumbnail: {}", e))?;

        Ok(())
    }

    /// Copy and optionally convert an image
    pub fn copy_image(source_path: &Path, dest_path: &Path, convert_to: Option<ImageFormat>) -> Result<(), String> {
        // Ensure parent directory exists
        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        if let Some(format) = convert_to {
            let img = image::open(source_path)
                .map_err(|e| format!("Failed to open image: {}", e))?;

            img.save_with_format(dest_path, format)
                .map_err(|e| format!("Failed to save image: {}", e))?;
        } else {
            fs::copy(source_path, dest_path)
                .map_err(|e| format!("Failed to copy image: {}", e))?;
        }

        Ok(())
    }

    /// Move an image to a new location
    pub fn move_image(source_path: &Path, dest_path: &Path) -> Result<(), String> {
        // Ensure parent directory exists
        if let Some(parent) = dest_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        fs::rename(source_path, dest_path)
            .map_err(|e| format!("Failed to move image: {}", e))?;

        Ok(())
    }

    /// Delete an image and its thumbnail
    pub fn delete_image(image_path: &Path, thumbnail_path: Option<&Path>) -> Result<(), String> {
        if image_path.exists() {
            fs::remove_file(image_path)
                .map_err(|e| format!("Failed to delete image: {}", e))?;
        }

        if let Some(thumb_path) = thumbnail_path {
            if thumb_path.exists() {
                fs::remove_file(thumb_path)
                    .map_err(|e| format!("Failed to delete thumbnail: {}", e))?;
            }
        }

        Ok(())
    }

    /// Get the base directory for the application
    pub fn get_base_dir() -> PathBuf {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("MusicArtistCurator")
    }

    /// Get the staging directory for candidate images
    pub fn get_staging_dir() -> PathBuf {
        Self::get_base_dir().join("staging").join("candidates")
    }

    /// Get the curated directory for approved images
    pub fn get_curated_dir() -> PathBuf {
        Self::get_base_dir().join("curated").join("images")
    }

    /// Get the thumbnails directory
    pub fn get_thumbnails_dir() -> PathBuf {
        Self::get_base_dir().join("thumbnails")
    }

    /// Get the database directory
    pub fn get_database_dir() -> PathBuf {
        Self::get_base_dir().join("database")
    }

    /// Initialize all required directories
    pub fn init_directories() -> Result<(), String> {
        let dirs = vec![
            Self::get_staging_dir(),
            Self::get_curated_dir(),
            Self::get_thumbnails_dir(),
            Self::get_database_dir(),
        ];

        for dir in dirs {
            fs::create_dir_all(&dir)
                .map_err(|e| format!("Failed to create directory {:?}: {}", dir, e))?;
        }

        Ok(())
    }

    /// Get artist-specific staging directory
    pub fn get_artist_staging_dir(artist_slug: &str) -> PathBuf {
        Self::get_staging_dir().join(artist_slug)
    }

    /// Get artist-specific curated directory
    pub fn get_artist_curated_dir(artist_slug: &str) -> PathBuf {
        Self::get_curated_dir().join(artist_slug)
    }

    /// Get artist-specific thumbnails directory
    pub fn get_artist_thumbnails_dir(artist_slug: &str) -> PathBuf {
        Self::get_thumbnails_dir().join(artist_slug)
    }
}

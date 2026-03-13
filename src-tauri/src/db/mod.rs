use rusqlite::{Connection, Result, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Artist {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub spotify_id: Option<String>,
    pub musicbrainz_id: Option<String>,
    pub popularity_score: i32,
    pub status: String,
    pub target_images: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Image {
    pub id: i64,
    pub artist_id: i64,
    pub filename: String,
    pub source: String,
    pub source_id: Option<String>,
    pub source_url: Option<String>,
    pub status: String,
    pub width: i32,
    pub height: i32,
    pub file_size: Option<i64>,
    pub photographer_name: Option<String>,
    pub photographer_url: Option<String>,
    pub license_type: Option<String>,
    pub local_path: Option<String>,
    pub remote_path: Option<String>,
    pub thumbnail_path: Option<String>,
    pub exif_data: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistStats {
    pub total_candidates: i32,
    pub approved: i32,
    pub rejected: i32,
    pub uploaded: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub key: String,
    pub value: String,
}

pub struct Database {
    pub conn: Mutex<Connection>,
}

impl Database {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let conn = Connection::open(db_path)?;
        let db = Database {
            conn: Mutex::new(conn),
        };
        db.init()?;
        Ok(db)
    }

    pub fn init(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS artists (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                slug TEXT NOT NULL UNIQUE,
                spotify_id TEXT,
                musicbrainz_id TEXT,
                popularity_score INTEGER DEFAULT 0,
                status TEXT DEFAULT 'pending' CHECK(status IN ('pending', 'in_progress', 'completed', 'needs_more')),
                target_images INTEGER DEFAULT 80,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_artists_slug ON artists(slug);
            CREATE INDEX IF NOT EXISTS idx_artists_status ON artists(status);
            CREATE INDEX IF NOT EXISTS idx_artists_popularity ON artists(popularity_score DESC);

            CREATE TABLE IF NOT EXISTS images (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE CASCADE,
                filename TEXT NOT NULL,
                source TEXT NOT NULL CHECK(source IN ('unsplash', 'pexels', 'flickr', 'wikimedia', 'musicbrainz', 'google', 'fanart_tv', 'theaudiodb', 'muzooka', 'discogs', 'manual')),
                source_id TEXT,
                source_url TEXT,
                status TEXT DEFAULT 'candidate' CHECK(status IN ('candidate', 'approved', 'rejected', 'uploaded')),
                width INTEGER NOT NULL,
                height INTEGER NOT NULL,
                file_size INTEGER,
                photographer_name TEXT,
                photographer_url TEXT,
                license_type TEXT,
                local_path TEXT,
                remote_path TEXT,
                thumbnail_path TEXT,
                exif_data TEXT,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_images_artist ON images(artist_id);
            CREATE INDEX IF NOT EXISTS idx_images_status ON images(status);
            CREATE INDEX IF NOT EXISTS idx_images_source ON images(source);
            CREATE UNIQUE INDEX IF NOT EXISTS idx_images_source_id ON images(source, source_id) WHERE source_id IS NOT NULL;

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at TEXT DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS sync_queue (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                image_id INTEGER NOT NULL REFERENCES images(id) ON DELETE CASCADE,
                status TEXT DEFAULT 'pending' CHECK(status IN ('pending', 'uploading', 'completed', 'failed')),
                attempts INTEGER DEFAULT 0,
                last_error TEXT,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );

            CREATE INDEX IF NOT EXISTS idx_sync_queue_status ON sync_queue(status);
            "
        )?;

        // Run migrations for existing databases
        self.migrate_images_source_constraint(&conn)?;

        Ok(())
    }

    /// Migrate images table to support new sources (musicbrainz, google, fanart_tv, theaudiodb, muzooka, discogs)
    fn migrate_images_source_constraint(&self, conn: &Connection) -> Result<()> {
        // Check if migration is needed by looking at table schema
        let mut stmt = conn.prepare("SELECT sql FROM sqlite_master WHERE type='table' AND name='images'")?;
        let sql: String = stmt.query_row([], |row| row.get(0))?;

        // If schema already includes 'theaudiodb', no migration needed
        if sql.contains("theaudiodb") {
            return Ok(());
        }

        // Need to recreate table with new constraint
        conn.execute_batch(
            "
            -- Create new table with updated constraint
            CREATE TABLE images_new (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                artist_id INTEGER NOT NULL REFERENCES artists(id) ON DELETE CASCADE,
                filename TEXT NOT NULL,
                source TEXT NOT NULL CHECK(source IN ('unsplash', 'pexels', 'flickr', 'wikimedia', 'musicbrainz', 'google', 'fanart_tv', 'theaudiodb', 'muzooka', 'discogs', 'manual')),
                source_id TEXT,
                source_url TEXT,
                status TEXT DEFAULT 'candidate' CHECK(status IN ('candidate', 'approved', 'rejected', 'uploaded')),
                width INTEGER NOT NULL,
                height INTEGER NOT NULL,
                file_size INTEGER,
                photographer_name TEXT,
                photographer_url TEXT,
                license_type TEXT,
                local_path TEXT,
                remote_path TEXT,
                thumbnail_path TEXT,
                exif_data TEXT,
                created_at TEXT DEFAULT (datetime('now')),
                updated_at TEXT DEFAULT (datetime('now'))
            );

            -- Copy existing data
            INSERT INTO images_new SELECT * FROM images;

            -- Drop old table
            DROP TABLE images;

            -- Rename new table
            ALTER TABLE images_new RENAME TO images;

            -- Recreate indexes
            CREATE INDEX idx_images_artist ON images(artist_id);
            CREATE INDEX idx_images_status ON images(status);
            CREATE INDEX idx_images_source ON images(source);
            CREATE UNIQUE INDEX idx_images_source_id ON images(source, source_id) WHERE source_id IS NOT NULL;
            "
        )?;

        Ok(())
    }

    // Artist operations
    pub fn create_artist(&self, name: &str, spotify_id: Option<&str>, musicbrainz_id: Option<&str>, popularity_score: i32) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        let slug = slug::slugify(name);

        conn.execute(
            "INSERT INTO artists (name, slug, spotify_id, musicbrainz_id, popularity_score) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![name, slug, spotify_id, musicbrainz_id, popularity_score],
        )?;

        Ok(conn.last_insert_rowid())
    }

    pub fn get_artist(&self, id: i64) -> Result<Option<Artist>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, slug, spotify_id, musicbrainz_id, popularity_score, status, target_images, created_at, updated_at FROM artists WHERE id = ?1"
        )?;

        let mut rows = stmt.query(params![id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Artist {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                spotify_id: row.get(3)?,
                musicbrainz_id: row.get(4)?,
                popularity_score: row.get(5)?,
                status: row.get(6)?,
                target_images: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_artist_by_slug(&self, slug: &str) -> Result<Option<Artist>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, slug, spotify_id, musicbrainz_id, popularity_score, status, target_images, created_at, updated_at FROM artists WHERE slug = ?1"
        )?;

        let mut rows = stmt.query(params![slug])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Artist {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                spotify_id: row.get(3)?,
                musicbrainz_id: row.get(4)?,
                popularity_score: row.get(5)?,
                status: row.get(6)?,
                target_images: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn list_artists(&self, status_filter: Option<&str>, limit: i32, offset: i32) -> Result<Vec<Artist>> {
        let conn = self.conn.lock().unwrap();

        let mut artists = Vec::new();

        let map_row = |row: &rusqlite::Row| -> rusqlite::Result<Artist> {
            Ok(Artist {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                spotify_id: row.get(3)?,
                musicbrainz_id: row.get(4)?,
                popularity_score: row.get(5)?,
                status: row.get(6)?,
                target_images: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        };

        match status_filter {
            Some(status) => {
                let mut stmt = conn.prepare(
                    "SELECT id, name, slug, spotify_id, musicbrainz_id, popularity_score, status, target_images, created_at, updated_at FROM artists WHERE status = ?1 ORDER BY popularity_score DESC LIMIT ?2 OFFSET ?3"
                )?;
                let rows = stmt.query_map(params![status, limit, offset], map_row)?;
                for artist in rows {
                    artists.push(artist?);
                }
            }
            None => {
                let mut stmt = conn.prepare(
                    "SELECT id, name, slug, spotify_id, musicbrainz_id, popularity_score, status, target_images, created_at, updated_at FROM artists ORDER BY popularity_score DESC LIMIT ?1 OFFSET ?2"
                )?;
                let rows = stmt.query_map(params![limit, offset], map_row)?;
                for artist in rows {
                    artists.push(artist?);
                }
            }
        }

        Ok(artists)
    }

    pub fn search_artists(&self, query: &str, limit: i32) -> Result<Vec<Artist>> {
        let conn = self.conn.lock().unwrap();
        let search_pattern = format!("%{}%", query);

        let mut stmt = conn.prepare(
            "SELECT id, name, slug, spotify_id, musicbrainz_id, popularity_score, status, target_images, created_at, updated_at
             FROM artists
             WHERE name LIKE ?1 OR slug LIKE ?1
             ORDER BY popularity_score DESC
             LIMIT ?2"
        )?;

        let rows = stmt.query_map(params![search_pattern, limit], |row| {
            Ok(Artist {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                spotify_id: row.get(3)?,
                musicbrainz_id: row.get(4)?,
                popularity_score: row.get(5)?,
                status: row.get(6)?,
                target_images: row.get(7)?,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?;

        let mut artists = Vec::new();
        for artist in rows {
            artists.push(artist?);
        }

        Ok(artists)
    }

    pub fn update_artist_status(&self, id: i64, status: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE artists SET status = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![status, id],
        )?;
        Ok(())
    }

    pub fn get_artist_stats(&self, artist_id: i64) -> Result<ArtistStats> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT
                COUNT(*) FILTER (WHERE status = 'candidate') as candidates,
                COUNT(*) FILTER (WHERE status = 'approved') as approved,
                COUNT(*) FILTER (WHERE status = 'rejected') as rejected,
                COUNT(*) FILTER (WHERE status = 'uploaded') as uploaded
             FROM images WHERE artist_id = ?1"
        )?;

        let stats = stmt.query_row(params![artist_id], |row| {
            Ok(ArtistStats {
                total_candidates: row.get(0)?,
                approved: row.get(1)?,
                rejected: row.get(2)?,
                uploaded: row.get(3)?,
            })
        })?;

        Ok(stats)
    }

    pub fn count_artists(&self, status_filter: Option<&str>) -> Result<i32> {
        let conn = self.conn.lock().unwrap();

        let count: i32 = match status_filter {
            Some(status) => {
                conn.query_row(
                    "SELECT COUNT(*) FROM artists WHERE status = ?1",
                    params![status],
                    |row| row.get(0),
                )?
            }
            None => {
                conn.query_row("SELECT COUNT(*) FROM artists", [], |row| row.get(0))?
            }
        };

        Ok(count)
    }

    // Image operations
    pub fn create_image(&self, artist_id: i64, filename: &str, source: &str, width: i32, height: i32,
                        source_id: Option<&str>, source_url: Option<&str>, photographer_name: Option<&str>,
                        photographer_url: Option<&str>, license_type: Option<&str>, local_path: Option<&str>) -> Result<i64> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "INSERT INTO images (artist_id, filename, source, width, height, source_id, source_url,
             photographer_name, photographer_url, license_type, local_path)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![artist_id, filename, source, width, height, source_id, source_url,
                    photographer_name, photographer_url, license_type, local_path],
        )?;

        Ok(conn.last_insert_rowid())
    }

    pub fn get_image(&self, id: i64) -> Result<Option<Image>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, artist_id, filename, source, source_id, source_url, status, width, height,
             file_size, photographer_name, photographer_url, license_type, local_path, remote_path,
             thumbnail_path, exif_data, created_at, updated_at FROM images WHERE id = ?1"
        )?;

        let mut rows = stmt.query(params![id])?;

        if let Some(row) = rows.next()? {
            Ok(Some(Image {
                id: row.get(0)?,
                artist_id: row.get(1)?,
                filename: row.get(2)?,
                source: row.get(3)?,
                source_id: row.get(4)?,
                source_url: row.get(5)?,
                status: row.get(6)?,
                width: row.get(7)?,
                height: row.get(8)?,
                file_size: row.get(9)?,
                photographer_name: row.get(10)?,
                photographer_url: row.get(11)?,
                license_type: row.get(12)?,
                local_path: row.get(13)?,
                remote_path: row.get(14)?,
                thumbnail_path: row.get(15)?,
                exif_data: row.get(16)?,
                created_at: row.get(17)?,
                updated_at: row.get(18)?,
            }))
        } else {
            Ok(None)
        }
    }

    pub fn get_candidate_images(&self, artist_id: i64, limit: i32) -> Result<Vec<Image>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, artist_id, filename, source, source_id, source_url, status, width, height,
             file_size, photographer_name, photographer_url, license_type, local_path, remote_path,
             thumbnail_path, exif_data, created_at, updated_at
             FROM images WHERE artist_id = ?1 AND status = 'candidate'
             ORDER BY created_at ASC LIMIT ?2"
        )?;

        let rows = stmt.query_map(params![artist_id, limit], |row| {
            Ok(Image {
                id: row.get(0)?,
                artist_id: row.get(1)?,
                filename: row.get(2)?,
                source: row.get(3)?,
                source_id: row.get(4)?,
                source_url: row.get(5)?,
                status: row.get(6)?,
                width: row.get(7)?,
                height: row.get(8)?,
                file_size: row.get(9)?,
                photographer_name: row.get(10)?,
                photographer_url: row.get(11)?,
                license_type: row.get(12)?,
                local_path: row.get(13)?,
                remote_path: row.get(14)?,
                thumbnail_path: row.get(15)?,
                exif_data: row.get(16)?,
                created_at: row.get(17)?,
                updated_at: row.get(18)?,
            })
        })?;

        let mut images = Vec::new();
        for image in rows {
            images.push(image?);
        }

        Ok(images)
    }

    pub fn get_approved_images(&self, artist_id: i64) -> Result<Vec<Image>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, artist_id, filename, source, source_id, source_url, status, width, height,
             file_size, photographer_name, photographer_url, license_type, local_path, remote_path,
             thumbnail_path, exif_data, created_at, updated_at
             FROM images WHERE artist_id = ?1 AND status IN ('approved', 'uploaded')
             ORDER BY created_at ASC"
        )?;

        let rows = stmt.query_map(params![artist_id], |row| {
            Ok(Image {
                id: row.get(0)?,
                artist_id: row.get(1)?,
                filename: row.get(2)?,
                source: row.get(3)?,
                source_id: row.get(4)?,
                source_url: row.get(5)?,
                status: row.get(6)?,
                width: row.get(7)?,
                height: row.get(8)?,
                file_size: row.get(9)?,
                photographer_name: row.get(10)?,
                photographer_url: row.get(11)?,
                license_type: row.get(12)?,
                local_path: row.get(13)?,
                remote_path: row.get(14)?,
                thumbnail_path: row.get(15)?,
                exif_data: row.get(16)?,
                created_at: row.get(17)?,
                updated_at: row.get(18)?,
            })
        })?;

        let mut images = Vec::new();
        for image in rows {
            images.push(image?);
        }

        Ok(images)
    }

    pub fn update_image_status(&self, id: i64, status: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE images SET status = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![status, id],
        )?;
        Ok(())
    }

    pub fn update_image_paths(&self, id: i64, local_path: Option<&str>, remote_path: Option<&str>, thumbnail_path: Option<&str>) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE images SET local_path = COALESCE(?1, local_path), remote_path = COALESCE(?2, remote_path),
             thumbnail_path = COALESCE(?3, thumbnail_path), updated_at = datetime('now') WHERE id = ?4",
            params![local_path, remote_path, thumbnail_path, id],
        )?;
        Ok(())
    }

    pub fn delete_image(&self, id: i64) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM images WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn image_exists_by_source(&self, source: &str, source_id: &str) -> Result<bool> {
        let conn = self.conn.lock().unwrap();
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM images WHERE source = ?1 AND source_id = ?2",
            params![source, source_id],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }

    // Settings operations
    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let conn = self.conn.lock().unwrap();
        let result: rusqlite::Result<String> = conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        );

        match result {
            Ok(value) => Ok(Some(value)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?1, ?2, datetime('now'))",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_all_settings(&self) -> Result<Vec<Settings>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare("SELECT key, value FROM settings")?;

        let rows = stmt.query_map([], |row| {
            Ok(Settings {
                key: row.get(0)?,
                value: row.get(1)?,
            })
        })?;

        let mut settings = Vec::new();
        for setting in rows {
            settings.push(setting?);
        }

        Ok(settings)
    }

    // Sync queue operations
    pub fn add_to_sync_queue(&self, image_id: i64) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sync_queue (image_id) VALUES (?1)",
            params![image_id],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_pending_sync_items(&self, limit: i32) -> Result<Vec<(i64, i64)>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, image_id FROM sync_queue WHERE status = 'pending' ORDER BY created_at ASC LIMIT ?1"
        )?;

        let rows = stmt.query_map(params![limit], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?;

        let mut items = Vec::new();
        for item in rows {
            items.push(item?);
        }

        Ok(items)
    }

    pub fn update_sync_queue_status(&self, id: i64, status: &str, error: Option<&str>) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE sync_queue SET status = ?1, last_error = ?2, attempts = attempts + 1, updated_at = datetime('now') WHERE id = ?3",
            params![status, error, id],
        )?;
        Ok(())
    }
}

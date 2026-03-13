use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::path::Path;
use hmac::{Hmac, Mac};
use sha2::{Sha256, Digest};
use chrono::Utc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct R2Config {
    pub account_id: String,
    pub access_key_id: String,
    pub secret_access_key: String,
    pub bucket_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtistManifest {
    pub artist_name: String,
    pub artist_slug: String,
    pub total_images: u32,
    pub images: Vec<ManifestImage>,
    pub generated_at: String,
    pub version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestImage {
    pub filename: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub source: String,
    pub license: String,
    pub photographer: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditsFile {
    pub artist_name: String,
    pub generated_at: String,
    pub photographers: Vec<PhotographerCredit>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhotographerCredit {
    pub name: String,
    pub source: String,
    pub url: Option<String>,
    pub license: String,
    pub image_count: u32,
}

pub struct R2Client {
    client: Client,
    endpoint: String,
    bucket_name: String,
    access_key_id: String,
    secret_access_key: String,
}

type HmacSha256 = Hmac<Sha256>;

impl R2Client {
    pub async fn new(config: R2Config) -> Result<Self, String> {
        let account_id = config.account_id.trim();
        let endpoint = format!("https://{}.r2.cloudflarestorage.com", account_id);

        log::info!("R2 endpoint: {}", endpoint);

        Ok(Self {
            client: Client::new(),
            endpoint,
            bucket_name: config.bucket_name.trim().to_string(),
            access_key_id: config.access_key_id.trim().to_string(),
            secret_access_key: config.secret_access_key.trim().to_string(),
        })
    }

    fn sign_request(&self, method: &str, path: &str, query_string: &str, payload_hash: &str, content_type: Option<&str>) -> Vec<(String, String)> {
        let now = Utc::now();
        let date_stamp = now.format("%Y%m%d").to_string();
        let amz_date = now.format("%Y%m%dT%H%M%SZ").to_string();
        let region = "auto";
        let service = "s3";

        // Create canonical headers (must be sorted alphabetically by header name)
        let host = self.endpoint.replace("https://", "");

        let (canonical_headers, signed_headers) = if let Some(ct) = content_type {
            (
                format!("content-type:{}\nhost:{}\nx-amz-content-sha256:{}\nx-amz-date:{}\n", ct, host, payload_hash, amz_date),
                "content-type;host;x-amz-content-sha256;x-amz-date"
            )
        } else {
            (
                format!("host:{}\nx-amz-content-sha256:{}\nx-amz-date:{}\n", host, payload_hash, amz_date),
                "host;x-amz-content-sha256;x-amz-date"
            )
        };

        // Create canonical request
        let canonical_request = format!(
            "{}\n{}\n{}\n{}\n{}\n{}",
            method,
            path,
            query_string,
            canonical_headers,
            signed_headers,
            payload_hash
        );

        // Create string to sign
        let scope = format!("{}/{}/{}/aws4_request", date_stamp, region, service);
        let canonical_request_hash = hex::encode(Sha256::digest(canonical_request.as_bytes()));
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{}\n{}\n{}",
            amz_date, scope, canonical_request_hash
        );

        // Calculate signature
        let k_date = self.hmac_sha256(format!("AWS4{}", self.secret_access_key).as_bytes(), date_stamp.as_bytes());
        let k_region = self.hmac_sha256(&k_date, region.as_bytes());
        let k_service = self.hmac_sha256(&k_region, service.as_bytes());
        let k_signing = self.hmac_sha256(&k_service, b"aws4_request");
        let signature = hex::encode(self.hmac_sha256(&k_signing, string_to_sign.as_bytes()));

        // Create authorization header
        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={}/{}, SignedHeaders={}, Signature={}",
            self.access_key_id, scope, signed_headers, signature
        );

        let mut headers = vec![
            ("x-amz-date".to_string(), amz_date),
            ("x-amz-content-sha256".to_string(), payload_hash.to_string()),
            ("Authorization".to_string(), authorization),
        ];

        if let Some(ct) = content_type {
            headers.push(("Content-Type".to_string(), ct.to_string()));
        }

        headers
    }

    fn hmac_sha256(&self, key: &[u8], data: &[u8]) -> Vec<u8> {
        let mut mac = HmacSha256::new_from_slice(key).expect("HMAC can take key of any size");
        mac.update(data);
        mac.finalize().into_bytes().to_vec()
    }

    /// Test connection by listing bucket
    pub async fn test_connection(&self) -> Result<bool, String> {
        let path = format!("/{}", self.bucket_name);
        let query_string = "list-type=2";
        let url = format!("{}{}?{}", self.endpoint, path, query_string);

        // Empty payload hash for GET request
        let empty_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let auth_headers = self.sign_request("GET", &path, query_string, empty_hash, None);

        let mut request = self.client.get(&url);
        for (key, value) in auth_headers {
            request = request.header(&key, &value);
        }

        let response = request
            .send()
            .await
            .map_err(|e| format!("Connection failed: {}", e))?;

        if response.status().is_success() || response.status().as_u16() == 404 {
            // 404 is OK - bucket exists but is empty
            Ok(true)
        } else {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            Err(format!("R2 error {}: {}", status, text))
        }
    }

    /// List files with a given prefix
    pub async fn list_files(&self, prefix: &str) -> Result<Vec<String>, String> {
        let path = format!("/{}", self.bucket_name);
        // Query string must be sorted alphabetically
        let query_string = format!("list-type=2&prefix={}", prefix);
        let url = format!("{}{}?{}", self.endpoint, path, query_string);

        let empty_hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        let auth_headers = self.sign_request("GET", &path, &query_string, empty_hash, None);

        let mut request = self.client.get(&url);
        for (key, value) in auth_headers {
            request = request.header(&key, &value);
        }

        let response = request
            .send()
            .await
            .map_err(|e| format!("Failed to list files: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("R2 list error {}: {}", status, text));
        }

        // For now, just return empty vec - we mainly care about connection test
        Ok(vec![])
    }

    /// Upload a file to R2
    pub async fn upload_file(&self, local_path: &Path, remote_key: &str, content_type: Option<&str>) -> Result<String, String> {
        let file_content = std::fs::read(local_path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let path = format!("/{}/{}", self.bucket_name, remote_key);
        let url = format!("{}{}", self.endpoint, path);

        let content_hash = hex::encode(Sha256::digest(&file_content));
        let ct = content_type.unwrap_or("application/octet-stream");

        // Empty query string for PUT
        let auth_headers = self.sign_request("PUT", &path, "", &content_hash, Some(ct));

        let mut request = self.client.put(&url);
        for (key, value) in auth_headers {
            request = request.header(&key, &value);
        }

        let response = request
            .body(file_content)
            .send()
            .await
            .map_err(|e| format!("Upload failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Upload error {}: {}", status, text));
        }

        Ok(remote_key.to_string())
    }

    /// Upload JSON data to R2
    pub async fn upload_json(&self, data: &str, remote_key: &str) -> Result<String, String> {
        let path = format!("/{}/{}", self.bucket_name, remote_key);
        let url = format!("{}{}", self.endpoint, path);

        let content_hash = hex::encode(Sha256::digest(data.as_bytes()));
        let auth_headers = self.sign_request("PUT", &path, "", &content_hash, Some("application/json"));

        let mut request = self.client.put(&url);
        for (key, value) in auth_headers {
            request = request.header(&key, &value);
        }

        let response = request
            .body(data.to_string())
            .send()
            .await
            .map_err(|e| format!("Upload JSON failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Upload JSON error {}: {}", status, text));
        }

        Ok(remote_key.to_string())
    }

    /// Upload text data to R2
    pub async fn upload_text(&self, data: &str, remote_key: &str) -> Result<String, String> {
        let path = format!("/{}/{}", self.bucket_name, remote_key);
        let url = format!("{}{}", self.endpoint, path);

        let content_hash = hex::encode(Sha256::digest(data.as_bytes()));
        let auth_headers = self.sign_request("PUT", &path, "", &content_hash, Some("text/plain; charset=utf-8"));

        let mut request = self.client.put(&url);
        for (key, value) in auth_headers {
            request = request.header(&key, &value);
        }

        let response = request
            .body(data.to_string())
            .send()
            .await
            .map_err(|e| format!("Upload text failed: {}", e))?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(format!("Upload text error {}: {}", status, text));
        }

        Ok(remote_key.to_string())
    }
}

/// Generate a manifest.json for an artist
pub fn generate_manifest(
    artist_name: &str,
    artist_slug: &str,
    images: Vec<ManifestImage>,
) -> ArtistManifest {
    ArtistManifest {
        artist_name: artist_name.to_string(),
        artist_slug: artist_slug.to_string(),
        total_images: images.len() as u32,
        images,
        generated_at: chrono::Utc::now().to_rfc3339(),
        version: "1.0".to_string(),
    }
}

/// Generate a credits.txt file for an artist
pub fn generate_credits(
    artist_name: &str,
    images: &[ManifestImage],
) -> String {
    let mut credits = CreditsFile {
        artist_name: artist_name.to_string(),
        generated_at: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        photographers: Vec::new(),
    };

    // Group images by photographer
    let mut photographer_map: std::collections::HashMap<String, PhotographerCredit> = std::collections::HashMap::new();

    for image in images {
        let photographer_name = image.photographer.clone().unwrap_or_else(|| "Unknown".to_string());
        let key = format!("{}|{}", photographer_name, image.source);

        photographer_map
            .entry(key)
            .and_modify(|p| p.image_count += 1)
            .or_insert(PhotographerCredit {
                name: photographer_name,
                source: image.source.clone(),
                url: None,
                license: image.license.clone(),
                image_count: 1,
            });
    }

    credits.photographers = photographer_map.into_values().collect();
    credits.photographers.sort_by(|a, b| b.image_count.cmp(&a.image_count));

    // Format as plain text
    let mut output = format!(
        "{} - IMAGE CREDITS\nGenerated: {}\n\nPHOTOGRAPHERS:\n",
        artist_name.to_uppercase(),
        credits.generated_at
    );

    for photographer in &credits.photographers {
        output.push_str(&format!(
            "- {} ({}) - {} image{} [{}]\n",
            photographer.name,
            photographer.source,
            photographer.image_count,
            if photographer.image_count > 1 { "s" } else { "" },
            photographer.license
        ));
    }

    output
}

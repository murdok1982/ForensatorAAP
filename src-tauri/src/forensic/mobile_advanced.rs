use serde::{Deserialize, Serialize};
use std::process::Stdio;
use tokio::process::Command;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WhatsAppMessage {
    pub id: String,
    pub remote_jid: String,
    pub from_me: bool,
    pub data: String,
    pub timestamp: String,
    pub media_url: Option<String>,
    pub media_mime: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalMessage {
    pub id: i64,
    pub thread_id: i64,
    pub address: String,
    pub body: String,
    pub date_sent: i64,
    pub date_received: i64,
    pub r#type: i32,
    pub read: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserHistoryEntry {
    pub url: String,
    pub title: String,
    pub visit_count: i64,
    pub last_visit: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoLocationPoint {
    pub latitude: f64,
    pub longitude: f64,
    pub timestamp: String,
    pub accuracy: Option<f64>,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExifData {
    pub file_path: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub datetime: Option<String>,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobileAdvancedResult {
    pub whatsapp_messages: Vec<WhatsAppMessage>,
    pub signal_messages: Vec<SignalMessage>,
    pub browser_history: Vec<BrowserHistoryEntry>,
    pub geo_locations: Vec<GeoLocationPoint>,
    pub exif_data: Vec<ExifData>,
}

pub async fn extract_whatsapp(database_path: &str) -> Result<Vec<WhatsAppMessage>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(database_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("WhatsApp DB open failed: {}", e)))?;

    #[allow(clippy::type_complexity)]
    let rows: Vec<(
        String,
        String,
        i32,
        String,
        i64,
        Option<String>,
        Option<String>,
    )> = sqlx::query_as(
        "SELECT key_remote_jid, COALESCE(data, ''), from_me, \
         datetime(timestamp/1000, 'unixepoch'), timestamp, \
         media_url, media_mime_type \
         FROM messages ORDER BY timestamp DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("WhatsApp query failed: {}", e)))?;

    pool.close().await;

    let messages = rows
        .into_iter()
        .map(|r| WhatsAppMessage {
            id: uuid::Uuid::new_v4().to_string(),
            remote_jid: r.0,
            from_me: r.2 != 0,
            data: r.1,
            timestamp: r.3,
            media_url: r.5,
            media_mime: r.6,
        })
        .collect();

    Ok(messages)
}

pub async fn extract_signal(database_path: &str) -> Result<Vec<SignalMessage>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(database_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Signal DB open failed: {}", e)))?;

    #[allow(clippy::type_complexity)]
    let rows: Vec<(i64, i64, String, String, i64, i64, i32, i32)> = sqlx::query_as(
        "SELECT _id, thread_id, address, body, date_sent, date_received, type, read \
         FROM sms ORDER BY date_sent DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Signal query failed: {}", e)))?;

    pool.close().await;

    let messages = rows
        .into_iter()
        .map(|r| SignalMessage {
            id: r.0,
            thread_id: r.1,
            address: r.2,
            body: r.3,
            date_sent: r.4,
            date_received: r.5,
            r#type: r.6,
            read: r.7 != 0,
        })
        .collect();

    Ok(messages)
}

pub async fn extract_chrome_history(database_path: &str) -> Result<Vec<BrowserHistoryEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(database_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Chrome History DB open failed: {}", e)))?;

    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT u.url, u.title, u.visit_count, v.visit_time \
         FROM urls u \
         LEFT JOIN visits v ON u.id = v.url \
         ORDER BY v.visit_time DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Chrome query failed: {}", e)))?;

    pool.close().await;

    let entries = rows
        .into_iter()
        .map(|r| BrowserHistoryEntry {
            url: r.0,
            title: r.1,
            visit_count: r.2,
            last_visit: chrome_time_to_iso(r.3),
            source: "chrome".to_string(),
        })
        .collect();

    Ok(entries)
}

pub async fn extract_firefox_history(database_path: &str) -> Result<Vec<BrowserHistoryEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(database_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Firefox places DB open failed: {}", e)))?;

    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT h.url, h.title, h.visit_count, h.last_visit_date \
         FROM moz_places h \
         WHERE h.visit_count > 0 \
         ORDER BY h.last_visit_date DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Firefox query failed: {}", e)))?;

    pool.close().await;

    let entries = rows
        .into_iter()
        .map(|r| BrowserHistoryEntry {
            url: r.0,
            title: r.1,
            visit_count: r.2,
            last_visit: microseconds_to_iso(r.3),
            source: "firefox".to_string(),
        })
        .collect();

    Ok(entries)
}

pub async fn extract_google_maps_cache(database_path: &str) -> Result<Vec<GeoLocationPoint>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(database_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Google Maps DB open failed: {}", e)))?;

    let rows: Vec<(f64, f64, i64)> = sqlx::query_as(
        "SELECT latitude, longitude, timestamp \
         FROM my_location_history \
         ORDER BY timestamp DESC",
    )
    .fetch_all(&pool)
    .await
    .unwrap_or_default();

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| GeoLocationPoint {
            latitude: r.0,
            longitude: r.1,
            timestamp: chrono::DateTime::from_timestamp(r.2 / 1000, 0)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default(),
            accuracy: None,
            source: "google_maps".to_string(),
        })
        .collect())
}

pub async fn extract_photo_exif(photo_dir: &str) -> Result<Vec<ExifData>> {
    let mut exif_data = Vec::new();
    let mut entries = tokio::fs::read_dir(photo_dir).await?;

    while let Some(entry) = entries.next_entry().await? {
        let path = entry.path();
        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        if !["jpg", "jpeg", "tiff", "heic", "heif"].contains(&extension.as_str()) {
            continue;
        }

        if let Ok(exif) = parse_exif_from_file(&path.to_string_lossy()).await {
            exif_data.push(exif);
        }
    }

    Ok(exif_data)
}

async fn parse_exif_from_file(file_path: &str) -> Result<ExifData> {
    let output = Command::new("exiftool")
        .arg("-j")
        .arg("-n")
        .arg(file_path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| ForensatorError::ExternalTool(format!("exiftool failed: {}", e)))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout)
        .map_err(|e| ForensatorError::Forensic(format!("EXIF parse error: {}", e)))?;

    let item = json
        .as_array()
        .and_then(|arr| arr.first())
        .ok_or_else(|| ForensatorError::Forensic("No EXIF data found".to_string()))?;

    let latitude = item.get("GPSLatitude").and_then(|v| v.as_f64());
    let longitude = item.get("GPSLongitude").and_then(|v| v.as_f64());
    let datetime = item
        .get("DateTimeOriginal")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let camera_make = item
        .get("Make")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let camera_model = item
        .get("Model")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    Ok(ExifData {
        file_path: file_path.to_string(),
        latitude,
        longitude,
        datetime,
        camera_make,
        camera_model,
    })
}

fn chrome_time_to_iso(chrome_time: i64) -> String {
    if chrome_time == 0 {
        return String::new();
    }
    let unix_micros = (chrome_time - 11644473600000000i64) * 100;
    let secs = unix_micros / 1_000_000;
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_default()
}

fn microseconds_to_iso(micros: i64) -> String {
    if micros == 0 {
        return String::new();
    }
    let secs = micros / 1_000_000;
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.to_rfc3339())
        .unwrap_or_default()
}

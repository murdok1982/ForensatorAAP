use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::error::{ForensatorError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserProfile {
    pub browser: String,
    pub profile_path: String,
    pub profile_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub url: String,
    pub title: String,
    pub visit_count: i64,
    pub last_visit_time: String,
    pub browser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieEntry {
    pub host: String,
    pub name: String,
    pub value: String,
    pub path: String,
    pub expires: String,
    pub secure: bool,
    pub http_only: bool,
    pub browser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginEntry {
    pub url: String,
    pub username: String,
    pub password_encrypted: String,
    pub form_submit_url: Option<String>,
    pub browser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkEntry {
    pub url: String,
    pub title: String,
    pub folder: String,
    pub date_added: String,
    pub browser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub url: String,
    pub target_path: String,
    pub total_bytes: i64,
    pub start_time: String,
    pub end_time: Option<String>,
    pub browser: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserForensicResult {
    pub browser: String,
    pub profiles: Vec<BrowserProfile>,
    pub history: Vec<HistoryEntry>,
    pub cookies: Vec<CookieEntry>,
    pub logins: Vec<LoginEntry>,
    pub bookmarks: Vec<BookmarkEntry>,
    pub downloads: Vec<DownloadEntry>,
}

pub async fn analyze_chrome(user_data_dir: &str) -> Result<BrowserForensicResult> {
    let profiles = find_chrome_profiles(user_data_dir).await?;
    let mut all_history = Vec::new();
    let mut all_cookies = Vec::new();
    let mut all_logins = Vec::new();
    let mut all_bookmarks = Vec::new();
    let all_downloads = Vec::new();

    for profile in &profiles {
        let history_db = format!("{}/History", profile.profile_path);
        if Path::new(&history_db).exists() {
            let history = extract_chrome_history(&history_db).await?;
            all_history.extend(history);
        }

        let cookies_db = format!("{}/Cookies", profile.profile_path);
        if Path::new(&cookies_db).exists() {
            let cookies = extract_chrome_cookies(&cookies_db).await?;
            all_cookies.extend(cookies);
        }

        let login_db = format!("{}/Login Data", profile.profile_path);
        if Path::new(&login_db).exists() {
            let logins = extract_chrome_logins(&login_db).await?;
            all_logins.extend(logins);
        }

        let bookmarks_file = format!("{}/Bookmarks", profile.profile_path);
        if Path::new(&bookmarks_file).exists() {
            let bookmarks = extract_chrome_bookmarks(&bookmarks_file).await?;
            all_bookmarks.extend(bookmarks);
        }
    }

    Ok(BrowserForensicResult {
        browser: "chrome".to_string(),
        profiles,
        history: all_history,
        cookies: all_cookies,
        logins: all_logins,
        bookmarks: all_bookmarks,
        downloads: all_downloads,
    })
}

pub async fn analyze_firefox(profile_dir: &str) -> Result<BrowserForensicResult> {
    let profiles = find_firefox_profiles(profile_dir).await?;
    let mut all_history = Vec::new();
    let mut all_cookies = Vec::new();
    let mut all_logins = Vec::new();
    let mut all_bookmarks = Vec::new();

    for profile in &profiles {
        let places_db = format!("{}/places.sqlite", profile.profile_path);
        if Path::new(&places_db).exists() {
            let history = extract_firefox_history(&places_db).await?;
            all_history.extend(history);

            let bookmarks = extract_firefox_bookmarks(&places_db).await?;
            all_bookmarks.extend(bookmarks);
        }

        let cookies_db = format!("{}/cookies.sqlite", profile.profile_path);
        if Path::new(&cookies_db).exists() {
            let cookies = extract_firefox_cookies(&cookies_db).await?;
            all_cookies.extend(cookies);
        }

        let formhistory_db = format!("{}/formhistory.sqlite", profile.profile_path);
        if Path::new(&formhistory_db).exists() {
            let logins = extract_firefox_form_history(&formhistory_db).await?;
            all_logins.extend(logins);
        }
    }

    Ok(BrowserForensicResult {
        browser: "firefox".to_string(),
        profiles,
        history: all_history,
        cookies: all_cookies,
        logins: all_logins,
        bookmarks: all_bookmarks,
        downloads: Vec::new(),
    })
}

async fn find_chrome_profiles(user_data_dir: &str) -> Result<Vec<BrowserProfile>> {
    let mut profiles = Vec::new();
    let dir_path = Path::new(user_data_dir);

    if !dir_path.exists() {
        return Ok(profiles);
    }

    let default_path = format!("{}/Default", user_data_dir);
    if Path::new(&default_path).exists() {
        profiles.push(BrowserProfile {
            browser: "chrome".to_string(),
            profile_path: default_path,
            profile_name: "Default".to_string(),
        });
    }

    let mut entries = tokio::fs::read_dir(user_data_dir).await?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with("Profile ") {
            let path = entry.path().to_string_lossy().to_string();
            profiles.push(BrowserProfile {
                browser: "chrome".to_string(),
                profile_path: path,
                profile_name: name,
            });
        }
    }

    Ok(profiles)
}

async fn find_firefox_profiles(profile_dir: &str) -> Result<Vec<BrowserProfile>> {
    let mut profiles = Vec::new();
    let dir_path = Path::new(profile_dir);

    if !dir_path.exists() {
        return Ok(profiles);
    }

    let mut entries = tokio::fs::read_dir(profile_dir).await?;
    while let Ok(Some(entry)) = entries.next_entry().await {
        if entry.metadata().await.map(|m| m.is_dir()).unwrap_or(false) {
            let name = entry.file_name().to_string_lossy().to_string();
            let path = entry.path().to_string_lossy().to_string();
            profiles.push(BrowserProfile {
                browser: "firefox".to_string(),
                profile_path: path,
                profile_name: name,
            });
        }
    }

    Ok(profiles)
}

async fn extract_chrome_history(db_path: &str) -> Result<Vec<HistoryEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Chrome History DB: {}", e)))?;

    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT url, title, visit_count, last_visit_time FROM urls ORDER BY last_visit_time DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Chrome history query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| HistoryEntry {
            url: r.0,
            title: r.1,
            visit_count: r.2,
            last_visit_time: chrome_time_to_iso(r.3),
            browser: "chrome".to_string(),
        })
        .collect())
}

async fn extract_chrome_cookies(db_path: &str) -> Result<Vec<CookieEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Chrome Cookies DB: {}", e)))?;

    let rows: Vec<(String, String, String, String, i64, i32, i32)> = sqlx::query_as(
        "SELECT host_key, name, encrypted_value, path, expires_utc, is_secure, is_httponly \
         FROM cookies ORDER BY expires_utc DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Chrome cookies query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| CookieEntry {
            host: r.0,
            name: r.1,
            value: hex::encode(r.2.as_bytes()),
            path: r.3,
            expires: chrome_time_to_iso(r.4),
            secure: r.5 != 0,
            http_only: r.6 != 0,
            browser: "chrome".to_string(),
        })
        .collect())
}

async fn extract_chrome_logins(db_path: &str) -> Result<Vec<LoginEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Chrome Login Data DB: {}", e)))?;

    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT origin_url, username_value, password_value, form_submit_url \
         FROM logins WHERE blacklisted_by_user = 0",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Chrome logins query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| LoginEntry {
            url: r.0,
            username: r.1,
            password_encrypted: hex::encode(r.2.as_bytes()),
            form_submit_url: if r.3.is_empty() { None } else { Some(r.3) },
            browser: "chrome".to_string(),
        })
        .collect())
}

async fn extract_chrome_bookmarks(file_path: &str) -> Result<Vec<BookmarkEntry>> {
    let content = tokio::fs::read_to_string(file_path).await?;
    let json: serde_json::Value = serde_json::from_str(&content)
        .map_err(|e| ForensatorError::Forensic(format!("Bookmarks JSON: {}", e)))?;

    let mut bookmarks = Vec::new();
    if let Some(roots) = json.get("roots").and_then(|v| v.as_object()) {
        for (_, root) in roots {
            extract_bookmark_tree(root, "", &mut bookmarks);
        }
    }

    Ok(bookmarks)
}

fn extract_bookmark_tree(
    node: &serde_json::Value,
    folder: &str,
    bookmarks: &mut Vec<BookmarkEntry>,
) {
    let node_type = node.get("type").and_then(|v| v.as_str()).unwrap_or("");

    if node_type == "folder" {
        let name = node.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let current_folder = if folder.is_empty() {
            name.to_string()
        } else {
            format!("{}/{}", folder, name)
        };

        if let Some(children) = node.get("children").and_then(|v| v.as_array()) {
            for child in children {
                extract_bookmark_tree(child, &current_folder, bookmarks);
            }
        }
    } else if node_type == "url" {
        bookmarks.push(BookmarkEntry {
            url: node
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            title: node
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            folder: folder.to_string(),
            date_added: node
                .get("date_added")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            browser: "chrome".to_string(),
        });
    }
}

async fn extract_firefox_history(db_path: &str) -> Result<Vec<HistoryEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Firefox places DB: {}", e)))?;

    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT url, title, visit_count, last_visit_date \
         FROM moz_places WHERE visit_count > 0 ORDER BY last_visit_date DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Firefox history query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| HistoryEntry {
            url: r.0,
            title: r.1,
            visit_count: r.2,
            last_visit_time: microseconds_to_iso(r.3),
            browser: "firefox".to_string(),
        })
        .collect())
}

async fn extract_firefox_bookmarks(db_path: &str) -> Result<Vec<BookmarkEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Firefox bookmarks DB: {}", e)))?;

    let rows: Vec<(String, String, String, i64)> = sqlx::query_as(
        "SELECT p.url, b.title, COALESCE(pf.title, ''), b.dateAdded \
         FROM moz_bookmarks b \
         JOIN moz_places p ON b.fk = p.id \
         LEFT JOIN moz_bookmarks pf ON b.parent = pf.id \
         WHERE b.type = 1",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Firefox bookmarks query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| BookmarkEntry {
            url: r.0,
            title: r.1,
            folder: r.2,
            date_added: microseconds_to_iso(r.3),
            browser: "firefox".to_string(),
        })
        .collect())
}

async fn extract_firefox_cookies(db_path: &str) -> Result<Vec<CookieEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Firefox cookies DB: {}", e)))?;

    let rows: Vec<(String, String, String, String, i64, i32, i32)> = sqlx::query_as(
        "SELECT host, name, value, path, expiry, isSecure, isHttpOnly \
         FROM moz_cookies ORDER BY expiry DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Firefox cookies query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| CookieEntry {
            host: r.0,
            name: r.1,
            value: r.2,
            path: r.3,
            expires: chrono::DateTime::from_timestamp(r.4, 0)
                .map(|dt| dt.to_rfc3339())
                .unwrap_or_default(),
            secure: r.5 != 0,
            http_only: r.6 != 0,
            browser: "firefox".to_string(),
        })
        .collect())
}

async fn extract_firefox_form_history(db_path: &str) -> Result<Vec<LoginEntry>> {
    let db = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(db_path)
        .read_only(true);

    let pool = sqlx::SqlitePool::connect_with(db)
        .await
        .map_err(|e| ForensatorError::Forensic(format!("Firefox form history DB: {}", e)))?;

    let rows: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT fieldname, value, firstUsed FROM moz_formhistory ORDER BY firstUsed DESC",
    )
    .fetch_all(&pool)
    .await
    .map_err(|e| ForensatorError::Forensic(format!("Firefox form history query: {}", e)))?;

    pool.close().await;

    Ok(rows
        .into_iter()
        .map(|r| LoginEntry {
            url: String::new(),
            username: r.0,
            password_encrypted: r.1,
            form_submit_url: None,
            browser: "firefox".to_string(),
        })
        .collect())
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

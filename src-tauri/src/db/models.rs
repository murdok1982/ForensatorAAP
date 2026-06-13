use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub full_name: Option<String>,
    pub badge_number: Option<String>,
    pub agency: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Case {
    pub id: String,
    pub case_number: String,
    pub title: String,
    pub description: Option<String>,
    pub examiner_id: String,
    pub status: String,
    pub priority: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub closed_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCase {
    pub case_number: String,
    pub title: String,
    pub description: Option<String>,
    pub examiner_id: String,
    pub priority: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Evidence {
    pub id: String,
    pub case_id: String,
    pub item_number: String,
    pub description: Option<String>,
    pub source_type: String,
    pub source_path: Option<String>,
    pub acquisition_method: Option<String>,
    pub sha256_hash: Option<String>,
    pub md5_hash: Option<String>,
    pub size_bytes: Option<i64>,
    pub acquired_at: String,
    pub acquired_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewEvidence {
    pub case_id: String,
    pub item_number: String,
    pub description: Option<String>,
    pub source_type: String,
    pub source_path: Option<String>,
    pub acquisition_method: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CustodyRecord {
    pub id: String,
    pub evidence_id: String,
    pub action: String,
    pub actor_id: String,
    pub timestamp: String,
    pub location: Option<String>,
    pub notes: Option<String>,
    pub previous_hash: Option<String>,
    pub current_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCustodyRecord {
    pub evidence_id: String,
    pub action: String,
    pub actor_id: String,
    pub location: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Analysis {
    pub id: String,
    pub evidence_id: String,
    pub module: String,
    pub status: String,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub findings_json: Option<String>,
    pub report_excerpt: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub analysis_id: String,
    pub evidence_id: String,
    pub module: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Report {
    pub id: String,
    pub case_id: String,
    pub report_type: String,
    pub title: String,
    pub content_json: Option<String>,
    pub pdf_path: Option<String>,
    pub html_path: Option<String>,
    pub generated_at: String,
    pub generated_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Session {
    pub id: String,
    pub user_id: String,
    pub token: String,
    pub created_at: String,
    pub expires_at: String,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: User,
    pub token: String,
}

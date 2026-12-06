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
    pub role: String,
    pub is_active: bool,
    pub must_change_password: bool,
    pub password_changed_at: Option<String>,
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
    pub deleted_at: Option<String>,
    pub legal_hold: bool,
    pub archived_at: Option<String>,
    pub created_by: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewCase {
    pub case_number: String,
    pub title: String,
    pub description: Option<String>,
    pub examiner_id: Option<String>,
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
    pub sha512_hash: Option<String>,
    pub status: String,
    pub verification_status: String,
    pub storage_path: Option<String>,
    pub is_working_copy: bool,
    pub parent_evidence_id: Option<String>,
    pub deleted_at: Option<String>,
    pub legal_hold: bool,
    pub updated_at: Option<String>,
    pub operation_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewEvidence {
    pub case_id: String,
    pub item_number: Option<String>,
    pub description: Option<String>,
    pub source_type: String,
    pub source_path: Option<String>,
    pub acquisition_method: Option<String>,
}

/// Legacy chain row. Kept only so old databases can still be read; new events
/// are written to `custody_events`.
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

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CustodyEventRow {
    pub event_id: String,
    pub case_id: String,
    pub evidence_id: String,
    pub acquisition_id: Option<String>,
    pub sequence: i64,
    pub actor_id: String,
    pub action: String,
    pub timestamp_utc: String,
    pub location: Option<String>,
    pub reason: Option<String>,
    pub previous_hash: Option<String>,
    pub current_hash: String,
    pub operation_id: String,
    pub tool_version: Option<String>,
    pub metadata_json: Option<String>,
    pub signature_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CaseAuditRow {
    pub event_id: String,
    pub case_id: String,
    pub sequence: i64,
    pub actor_id: String,
    pub action: String,
    pub timestamp_utc: String,
    pub reason: Option<String>,
    pub previous_hash: Option<String>,
    pub current_hash: String,
    pub operation_id: String,
    pub tool_version: Option<String>,
    pub metadata_json: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CaseMember {
    pub case_id: String,
    pub user_id: String,
    pub case_role: String,
    pub granted_by: String,
    pub granted_at: String,
    pub revoked_at: Option<String>,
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
    pub error_message: Option<String>,
    pub operation_id: Option<String>,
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
    pub manifest_path: Option<String>,
    pub report_hash: Option<String>,
    pub manifest_hash: Option<String>,
    pub status: String,
    pub report_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ReportArtifact {
    pub id: String,
    pub report_id: String,
    pub artifact_type: String,
    pub path: String,
    pub sha256: String,
    pub size_bytes: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AcquisitionManifestRow {
    pub acquisition_id: String,
    pub case_id: String,
    pub evidence_id: String,
    pub operator_id: String,
    pub method: String,
    pub tool_name: String,
    pub tool_version: String,
    pub container_format: String,
    pub source_hash_sha256: Option<String>,
    pub destination_hash_sha256: String,
    pub destination_hash_sha512: String,
    pub verification_status: String,
    pub manifest_json: String,
    pub manifest_hash: String,
    pub manifest_path: Option<String>,
    pub signature_json: Option<String>,
    pub created_at: String,
}

/// Session as exposed to application code. The database stores only
/// `token_hash`; the bearer token never round-trips through the database.
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct AuthSession {
    pub id: String,
    pub user_id: String,
    #[serde(skip_serializing)]
    pub token_hash: String,
    pub created_at: String,
    pub expires_at: String,
    pub last_seen_at: Option<String>,
    pub revoked_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ToolRegistryEntry {
    pub id: String,
    pub name: String,
    pub absolute_path: String,
    pub version: Option<String>,
    pub binary_sha256: Option<String>,
    pub platforms: String,
    pub capabilities: String,
    pub limitations: Option<String>,
    pub last_verified_at: Option<String>,
    pub verification_status: String,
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

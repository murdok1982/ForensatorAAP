-- ============================================================================
-- 003_evidence_integrity.sql
-- Hardening of the data model for evidence integrity and chain of custody.
--
-- Notes:
-- * This migration is additive. It never drops or rewrites evidence tables.
-- * The pre-seeded `admin` account from migration 001 is deactivated because a
--   known default credential is a critical vulnerability. A first-run bootstrap
--   command must create a new administrator with an operator-chosen password.
-- * Custody and case-audit tables are append-only (SQL triggers). This is
--   tamper-EVIDENT, not tamper-proof: a local attacker with database write
--   access can still rewrite history, which is why signed manifests exist.
-- ============================================================================

-- ---------------------------------------------------------------------------
-- Users: roles, activation and password lifecycle
-- ---------------------------------------------------------------------------
ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'READ_ONLY';
ALTER TABLE users ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1;
ALTER TABLE users ADD COLUMN must_change_password INTEGER NOT NULL DEFAULT 0;
ALTER TABLE users ADD COLUMN password_changed_at TEXT;

UPDATE users
SET is_active = 0,
    must_change_password = 1
WHERE id = 'admin-001' AND username = 'admin';

-- ---------------------------------------------------------------------------
-- Cases: soft delete, legal hold, archive and explicit creator
-- ---------------------------------------------------------------------------
ALTER TABLE cases ADD COLUMN deleted_at TEXT;
ALTER TABLE cases ADD COLUMN legal_hold INTEGER NOT NULL DEFAULT 0;
ALTER TABLE cases ADD COLUMN archived_at TEXT;
ALTER TABLE cases ADD COLUMN created_by TEXT;

UPDATE cases SET created_by = examiner_id WHERE created_by IS NULL;

-- ---------------------------------------------------------------------------
-- Evidences: lifecycle, verification state and original/working-copy linkage
-- ---------------------------------------------------------------------------
ALTER TABLE evidences ADD COLUMN sha512_hash TEXT;
ALTER TABLE evidences ADD COLUMN status TEXT NOT NULL DEFAULT 'REGISTERED';
ALTER TABLE evidences ADD COLUMN verification_status TEXT NOT NULL DEFAULT 'UNVERIFIED';
ALTER TABLE evidences ADD COLUMN storage_path TEXT;
ALTER TABLE evidences ADD COLUMN is_working_copy INTEGER NOT NULL DEFAULT 0;
ALTER TABLE evidences ADD COLUMN parent_evidence_id TEXT;
ALTER TABLE evidences ADD COLUMN deleted_at TEXT;
ALTER TABLE evidences ADD COLUMN legal_hold INTEGER NOT NULL DEFAULT 0;
ALTER TABLE evidences ADD COLUMN updated_at TEXT;
ALTER TABLE evidences ADD COLUMN operation_id TEXT;

UPDATE evidences SET storage_path = source_path WHERE storage_path IS NULL;

-- ---------------------------------------------------------------------------
-- Analyses: explicit failure state and operation correlation
-- ---------------------------------------------------------------------------
ALTER TABLE analyses ADD COLUMN error_message TEXT;
ALTER TABLE analyses ADD COLUMN operation_id TEXT;

-- ---------------------------------------------------------------------------
-- Reports: integrity manifest and lifecycle
-- ---------------------------------------------------------------------------
ALTER TABLE reports ADD COLUMN manifest_path TEXT;
ALTER TABLE reports ADD COLUMN report_hash TEXT;
ALTER TABLE reports ADD COLUMN manifest_hash TEXT;
ALTER TABLE reports ADD COLUMN status TEXT NOT NULL DEFAULT 'DRAFT';
ALTER TABLE reports ADD COLUMN report_version TEXT NOT NULL DEFAULT '1.0';

-- ---------------------------------------------------------------------------
-- Case members: explicit per-case access control
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS case_members (
    case_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    case_role TEXT NOT NULL DEFAULT 'EXAMINER',
    granted_by TEXT NOT NULL,
    granted_at TEXT NOT NULL,
    revoked_at TEXT,
    PRIMARY KEY (case_id, user_id),
    FOREIGN KEY (case_id) REFERENCES cases(id),
    FOREIGN KEY (user_id) REFERENCES users(id),
    FOREIGN KEY (granted_by) REFERENCES users(id)
);

CREATE INDEX IF NOT EXISTS idx_case_members_user ON case_members(user_id);

-- ---------------------------------------------------------------------------
-- Case audit events: one chain per case (no evidence_id overloading)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS case_audit_events (
    event_id TEXT PRIMARY KEY NOT NULL,
    case_id TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    actor_id TEXT NOT NULL,
    action TEXT NOT NULL,
    timestamp_utc TEXT NOT NULL,
    reason TEXT,
    previous_hash TEXT,
    current_hash TEXT NOT NULL,
    operation_id TEXT NOT NULL,
    tool_version TEXT,
    metadata_json TEXT,
    UNIQUE (case_id, sequence),
    FOREIGN KEY (case_id) REFERENCES cases(id),
    FOREIGN KEY (actor_id) REFERENCES users(id)
);

CREATE INDEX IF NOT EXISTS idx_case_audit_case ON case_audit_events(case_id, sequence);

-- ---------------------------------------------------------------------------
-- Evidence custody events: one chain per evidence
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS custody_events (
    event_id TEXT PRIMARY KEY NOT NULL,
    case_id TEXT NOT NULL,
    evidence_id TEXT NOT NULL,
    acquisition_id TEXT,
    sequence INTEGER NOT NULL,
    actor_id TEXT NOT NULL,
    action TEXT NOT NULL,
    timestamp_utc TEXT NOT NULL,
    location TEXT,
    reason TEXT,
    previous_hash TEXT,
    current_hash TEXT NOT NULL,
    operation_id TEXT NOT NULL,
    tool_version TEXT,
    metadata_json TEXT,
    signature_json TEXT,
    UNIQUE (evidence_id, sequence),
    FOREIGN KEY (case_id) REFERENCES cases(id),
    FOREIGN KEY (evidence_id) REFERENCES evidences(id),
    FOREIGN KEY (actor_id) REFERENCES users(id)
);

CREATE INDEX IF NOT EXISTS idx_custody_events_evidence ON custody_events(evidence_id, sequence);

-- ---------------------------------------------------------------------------
-- Acquisition manifests
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS acquisition_manifests (
    acquisition_id TEXT PRIMARY KEY NOT NULL,
    case_id TEXT NOT NULL,
    evidence_id TEXT NOT NULL,
    operator_id TEXT NOT NULL,
    method TEXT NOT NULL,
    tool_name TEXT NOT NULL,
    tool_version TEXT NOT NULL,
    container_format TEXT NOT NULL,
    source_hash_sha256 TEXT,
    destination_hash_sha256 TEXT NOT NULL,
    destination_hash_sha512 TEXT NOT NULL,
    verification_status TEXT NOT NULL,
    manifest_json TEXT NOT NULL,
    manifest_hash TEXT NOT NULL,
    manifest_path TEXT,
    signature_json TEXT,
    created_at TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(id),
    FOREIGN KEY (evidence_id) REFERENCES evidences(id),
    FOREIGN KEY (operator_id) REFERENCES users(id)
);

CREATE INDEX IF NOT EXISTS idx_acquisition_evidence ON acquisition_manifests(evidence_id);

-- ---------------------------------------------------------------------------
-- Report artifact hashes (final values live outside the document itself)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS report_artifacts (
    id TEXT PRIMARY KEY NOT NULL,
    report_id TEXT NOT NULL,
    artifact_type TEXT NOT NULL,
    path TEXT NOT NULL,
    sha256 TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (report_id) REFERENCES reports(id)
);

CREATE INDEX IF NOT EXISTS idx_report_artifacts_report ON report_artifacts(report_id);

-- ---------------------------------------------------------------------------
-- Hashed authentication sessions (the raw bearer token is never stored)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS auth_sessions (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL,
    token_hash TEXT NOT NULL UNIQUE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    last_seen_at TEXT,
    revoked_at TEXT,
    FOREIGN KEY (user_id) REFERENCES users(id)
);

CREATE INDEX IF NOT EXISTS idx_auth_sessions_user ON auth_sessions(user_id);

-- ---------------------------------------------------------------------------
-- First-run bootstrap state and application settings
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT OR IGNORE INTO app_settings (key, value, updated_at)
VALUES ('bootstrap_completed', '0', datetime('now'));

-- ---------------------------------------------------------------------------
-- Tool registry (declared requirements, versions and limits)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS tool_registry (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    absolute_path TEXT NOT NULL,
    version TEXT,
    binary_sha256 TEXT,
    platforms TEXT NOT NULL,
    capabilities TEXT NOT NULL,
    limitations TEXT,
    last_verified_at TEXT,
    verification_status TEXT NOT NULL DEFAULT 'UNVERIFIED'
);

-- ---------------------------------------------------------------------------
-- Alert acknowledgement state (alerts themselves are derived from analyses)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS alert_reads (
    alert_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    read_at TEXT NOT NULL,
    PRIMARY KEY (alert_id, user_id),
    FOREIGN KEY (user_id) REFERENCES users(id)
);

-- ---------------------------------------------------------------------------
-- Security events (authentication, bootstrap, key operations)
-- ---------------------------------------------------------------------------
CREATE TABLE IF NOT EXISTS security_events (
    id TEXT PRIMARY KEY NOT NULL,
    actor_id TEXT,
    username TEXT,
    action TEXT NOT NULL,
    timestamp_utc TEXT NOT NULL,
    detail TEXT,
    FOREIGN KEY (actor_id) REFERENCES users(id)
);

CREATE INDEX IF NOT EXISTS idx_security_events_time ON security_events(timestamp_utc);

-- ---------------------------------------------------------------------------
-- Append-only guards
-- ---------------------------------------------------------------------------
CREATE TRIGGER IF NOT EXISTS custody_events_no_update
BEFORE UPDATE ON custody_events
BEGIN
    SELECT RAISE(ABORT, 'custody_events is append-only');
END;

CREATE TRIGGER IF NOT EXISTS custody_events_no_delete
BEFORE DELETE ON custody_events
BEGIN
    SELECT RAISE(ABORT, 'custody_events is append-only');
END;

CREATE TRIGGER IF NOT EXISTS case_audit_events_no_update
BEFORE UPDATE ON case_audit_events
BEGIN
    SELECT RAISE(ABORT, 'case_audit_events is append-only');
END;

CREATE TRIGGER IF NOT EXISTS case_audit_events_no_delete
BEFORE DELETE ON case_audit_events
BEGIN
    SELECT RAISE(ABORT, 'case_audit_events is append-only');
END;

CREATE TRIGGER IF NOT EXISTS security_events_no_update
BEFORE UPDATE ON security_events
BEGIN
    SELECT RAISE(ABORT, 'security_events is append-only');
END;

CREATE TRIGGER IF NOT EXISTS security_events_no_delete
BEFORE DELETE ON security_events
BEGIN
    SELECT RAISE(ABORT, 'security_events is append-only');
END;

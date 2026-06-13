CREATE TABLE IF NOT EXISTS users (
    id TEXT PRIMARY KEY NOT NULL,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    full_name TEXT,
    badge_number TEXT,
    agency TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS cases (
    id TEXT PRIMARY KEY NOT NULL,
    case_number TEXT UNIQUE NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    examiner_id TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'open',
    priority TEXT DEFAULT 'medium',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    closed_at TEXT,
    FOREIGN KEY (examiner_id) REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS evidences (
    id TEXT PRIMARY KEY NOT NULL,
    case_id TEXT NOT NULL,
    item_number TEXT NOT NULL,
    description TEXT,
    source_type TEXT NOT NULL,
    source_path TEXT,
    acquisition_method TEXT,
    sha256_hash TEXT,
    md5_hash TEXT,
    size_bytes INTEGER,
    acquired_at TEXT NOT NULL,
    acquired_by TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(id),
    FOREIGN KEY (acquired_by) REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS custody_chain (
    id TEXT PRIMARY KEY NOT NULL,
    evidence_id TEXT NOT NULL,
    action TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    location TEXT,
    notes TEXT,
    previous_hash TEXT,
    current_hash TEXT NOT NULL,
    FOREIGN KEY (evidence_id) REFERENCES evidences(id),
    FOREIGN KEY (actor_id) REFERENCES users(id)
);

CREATE TABLE IF NOT EXISTS analyses (
    id TEXT PRIMARY KEY NOT NULL,
    evidence_id TEXT NOT NULL,
    module TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    started_at TEXT,
    completed_at TEXT,
    findings_json TEXT,
    report_excerpt TEXT,
    FOREIGN KEY (evidence_id) REFERENCES evidences(id)
);

CREATE TABLE IF NOT EXISTS reports (
    id TEXT PRIMARY KEY NOT NULL,
    case_id TEXT NOT NULL,
    report_type TEXT NOT NULL,
    title TEXT NOT NULL,
    content_json TEXT,
    pdf_path TEXT,
    html_path TEXT,
    generated_at TEXT NOT NULL,
    generated_by TEXT NOT NULL,
    FOREIGN KEY (case_id) REFERENCES cases(id),
    FOREIGN KEY (generated_by) REFERENCES users(id)
);

INSERT OR IGNORE INTO users (id, username, password_hash, full_name, badge_number, agency, created_at)
VALUES (
    'admin-001',
    'admin',
    '$2b$12$LJ3m4ys3Gl4kOzlGwPf5xeQMHSn8dURAKIcITPlPSWgFmOqfeATm',
    'Administrador del Sistema',
    'ADMIN-001',
    'ForensatorAAP',
    '2026-01-01T00:00:00Z'
);

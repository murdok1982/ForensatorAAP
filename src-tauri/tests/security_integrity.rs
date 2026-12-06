//! Integration tests for the database, custody chain and raw acquisition.
//!
//! These run against a real SQLite database created through the production
//! migration path. They do not require any external forensic tool.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use forensator_aap::acquisition::raw::acquire_raw;
use forensator_aap::custody::chain;
use forensator_aap::db;

fn temp_db(name: &str) -> (PathBuf, PathBuf) {
    let dir = std::env::temp_dir().join(format!("forensator-test-{name}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("forensator.db");
    (dir, db_path)
}

async fn insert_user(pool: &sqlx::SqlitePool, id: &str, username: &str, role: &str) {
    sqlx::query(
        "INSERT INTO users (id, username, password_hash, full_name, created_at, role,
                            is_active, must_change_password, password_changed_at)
         VALUES (?1, ?2, '$2b$12$0123456789012345678901234567890123456789012345678901234567890123',
                 'Test User', '2026-01-01T00:00:00Z', ?3, 1, 0, '2026-01-01T00:00:00Z')",
    )
    .bind(id)
    .bind(username)
    .bind(role)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_case(pool: &sqlx::SqlitePool, case_id: &str, user_id: &str) {
    sqlx::query(
        "INSERT INTO cases (id, case_number, title, examiner_id, status, created_at, updated_at, created_by)
         VALUES (?1, ?2, 'Test case', ?3, 'open', '2026-01-01T00:00:00Z',
                 '2026-01-01T00:00:00Z', ?3)",
    )
    .bind(case_id)
    .bind(format!("CASE-{case_id}"))
    .bind(user_id)
    .execute(pool)
    .await
    .unwrap();
}

async fn insert_evidence(pool: &sqlx::SqlitePool, evidence_id: &str, case_id: &str, user_id: &str) {
    sqlx::query(
        "INSERT INTO evidences (id, case_id, item_number, source_type, acquired_at, acquired_by,
                                status, verification_status)
         VALUES (?1, ?2, 'ITEM-0001', 'disk', '2026-01-01T00:00:00Z', ?3,
                 'REGISTERED', 'UNVERIFIED')",
    )
    .bind(evidence_id)
    .bind(case_id)
    .bind(user_id)
    .execute(pool)
    .await
    .unwrap();
}

#[tokio::test]
async fn migrations_enable_foreign_keys_and_disable_default_admin() {
    let (dir, db_path) = temp_db("migrations");
    let pool = db::init_db(&db_path).await.unwrap();

    let fk: (i64,) = sqlx::query_as("PRAGMA foreign_keys")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(fk.0, 1);

    let (active, exists, password_hash): (i64, i64, String) = sqlx::query_as(
        "SELECT is_active, COUNT(*), COALESCE(MAX(password_hash), '') FROM users WHERE id = 'admin-001'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(exists, 1);
    assert_eq!(active, 0, "the pre-seeded admin account must be disabled");
    assert_ne!(
        password_hash, "$2b$12$LJ3m4ys3Gl4kOzlGwPf5xeQMHSn8dURAKIcITPlPSWgFmOqfeATm",
        "the known default verifier must be destroyed"
    );

    // The append-only custody table must exist after migrations.
    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM custody_events")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count.0, 0);

    pool.close().await;
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn case_audit_events_use_the_case_foreign_key() {
    let (dir, db_path) = temp_db("case-audit");
    let pool = db::init_db(&db_path).await.unwrap();
    insert_user(&pool, "user-1", "examiner1", "EXAMINER").await;
    insert_case(&pool, "case-1", "user-1").await;

    // This is the exact operation that used to fail: a case id was written into
    // custody_chain.evidence_id, violating its foreign key.
    let event = chain::record_case_event(
        &pool,
        "case-1",
        "user-1",
        "CASE_CREATED",
        Some("integration test"),
        "op-1",
        None,
    )
    .await
    .unwrap();
    assert_eq!(event.sequence, 1);

    let verification = chain::verify_case_audit(&pool, "case-1").await.unwrap();
    assert!(verification.valid, "{:?}", verification.errors);

    pool.close().await;
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn evidence_custody_chain_is_verifiable_and_append_only() {
    let (dir, db_path) = temp_db("custody");
    let pool = db::init_db(&db_path).await.unwrap();
    insert_user(&pool, "user-1", "examiner1", "EXAMINER").await;
    insert_case(&pool, "case-1", "user-1").await;
    insert_evidence(&pool, "ev-1", "case-1", "user-1").await;

    chain::record_evidence_event(
        &pool,
        "case-1",
        "ev-1",
        None,
        "user-1",
        "REGISTERED",
        Some("registered"),
        "op-1",
        None,
    )
    .await
    .unwrap();
    chain::record_evidence_event(
        &pool,
        "case-1",
        "ev-1",
        None,
        "user-1",
        "SEALED",
        Some("sealed"),
        "op-2",
        None,
    )
    .await
    .unwrap();

    assert!(chain::verify_chain_integrity(&pool, "ev-1").await.unwrap());

    let update =
        sqlx::query("UPDATE custody_events SET action = 'TAMPERED' WHERE evidence_id = 'ev-1'")
            .execute(&pool)
            .await;
    assert!(update.is_err(), "append-only trigger must block updates");

    let delete = sqlx::query("DELETE FROM custody_events WHERE evidence_id = 'ev-1'")
        .execute(&pool)
        .await;
    assert!(delete.is_err(), "append-only trigger must block deletes");

    pool.close().await;
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn raw_acquisition_verifies_the_destination_independently() {
    let dir = std::env::temp_dir().join(format!("forensator-raw-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.bin");
    let destination = dir.join("image.raw");
    let payload: Vec<u8> = (0..(2 * 1024 * 1024 + 123))
        .map(|i| (i % 251) as u8)
        .collect();
    std::fs::write(&source, &payload).unwrap();

    let cancel = AtomicBool::new(false);
    let result = acquire_raw(&source, &destination, &cancel, &|_, _| {}).unwrap();
    assert!(result.verified);
    assert_eq!(
        result.source_digests.sha256,
        result.destination_digests.sha256
    );
    assert_eq!(result.source_digests.size_bytes, payload.len() as u64);
    assert_eq!(
        forensator_core::hash::hash_file(&source).unwrap().sha256,
        result.source_digests.sha256
    );

    // Tampering with the destination must be detectable by re-hashing it.
    let mut bytes = std::fs::read(&destination).unwrap();
    bytes[1024] ^= 0xFF;
    std::fs::write(&destination, &bytes).unwrap();
    let tampered = forensator_core::hash::hash_file(&destination).unwrap();
    assert_ne!(tampered.sha256, result.source_digests.sha256);

    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn raw_acquisition_refuses_to_overwrite_an_existing_artifact() {
    let dir =
        std::env::temp_dir().join(format!("forensator-raw-overwrite-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = dir.join("source.bin");
    let destination = dir.join("image.raw");
    std::fs::write(&source, b"source").unwrap();
    std::fs::write(&destination, b"existing evidence").unwrap();

    let cancel = AtomicBool::new(false);
    let error = acquire_raw(&source, &destination, &cancel, &|_, _| {}).unwrap_err();
    assert!(error.to_string().contains("destino"));
    assert_eq!(std::fs::read(&destination).unwrap(), b"existing evidence");

    let _ = std::fs::remove_dir_all(dir);
}

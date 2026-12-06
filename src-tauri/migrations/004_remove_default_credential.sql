-- ============================================================================
-- 004_remove_default_credential.sql
--
-- Migration 001 shipped a seeded administrator with a publicly known bcrypt
-- hash. Migration 003 disabled the account; this migration also destroys the
-- known verifier so that the old default password cannot be used even if an
-- operator re-enables the row by mistake.
--
-- The replacement hash was generated from a random UUID whose plaintext was
-- discarded. It is not a usable credential.
-- ============================================================================

UPDATE users
SET password_hash = '$2b$12$jfGJ9oD4.sUye72PXNFcp.rLv0GgRJC3WggmoJerBuqoJNEt7MuJ.'
WHERE id = 'admin-001'
  AND is_active = 0
  AND password_hash = '$2b$12$LJ3m4ys3Gl4kOzlGwPf5xeQMHSn8dURAKIcITPlPSWgFmOqfeATm';

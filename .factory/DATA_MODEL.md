# DATA MODEL

## Entidades y relaciones

```text
users 1──N cases (examiner_id, created_by)
users 1──N case_members N──1 cases
cases 1──N evidences
evidences 1──N custody_events
cases 1──N case_audit_events
evidences 1──N acquisition_manifests (también FK case_id)
evidences 1──N analyses
cases 1──N reports 1──N report_artifacts
users 1──N auth_sessions
users 1──N login_attempts (por username, no FK)
users 1──N security_events
users 1──N alert_reads
```

## Reglas de integridad

- `evidences.case_id` → `cases.id`; `custody_events.evidence_id` → `evidences.id`.
- `case_audit_events.case_id` → `cases.id` y **no** usa `evidence_id`.
- `custody_events` y `case_audit_events` tienen `UNIQUE(entity, sequence)` y
  triggers `BEFORE UPDATE/DELETE` que abortan.
- `auth_sessions.token_hash` es `UNIQUE`; no existe columna con el token.
- Borrado lógico: `cases.deleted_at`, `evidences.deleted_at`; `legal_hold`
  bloquea la baja.
- `reports` guarda `manifest_path`, `manifest_hash`, `report_hash`, `status`,
  `report_version`; los hashes finales viven fuera del documento.

## Migraciones

- `001_initial.sql`: esquema base.
- `002_sessions.sql`: sesiones y login_attempts (legado).
- `003_evidence_integrity.sql`: endurecimiento, tablas nuevas y triggers.
- `004_remove_default_credential.sql`: destruye el verificador bcrypt público de la cuenta sembrada.

SQLx aplica checksums; una migración ya aplicada no se edita.

## Pendiente

- Cifrado en reposo.
- Firma por evento.
- Anclaje externo del head de cadena.

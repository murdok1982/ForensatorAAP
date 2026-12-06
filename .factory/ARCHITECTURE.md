# SYSTEM ARCHITECTURE & DESIGN SYSTEM BLUEPRINT

- **Project Name:** ForensatorAAP 2.0
- **Architecture Status:** `REVISED_BY_ITERATION_1`
- **Primary Runtime & Stack:** Tauri 2 + Rust 2021 + SQLite/SQLx + React 18 + TypeScript strict + Vite + Tailwind
- **Last Updated By:** `@architect`

---

## 1. TECH STACK & PINNED DEPENDENCIES

| Layer | Technology / Package | Version | Purpose & Architectural Justification |
| :--- | :--- | :--- | :--- |
| **Frontend / UI** | React + Tailwind + Lucide + Recharts | React 18.3, Tailwind 3.4 | Interfaz local de alta densidad |
| **Backend / API** | Tauri 2 commands (Rust) | Tauri 2 | IPC local, sin servidor ni nube |
| **Validation** | serde + validación explícita + núcleo core | Rust 1.100 | Frontera IPC y validación de dominio |
| **Database / ORM** | SQLite + SQLx `migrate!` | SQLx 0.8 | Migraciones versionadas y transaccionales |
| **Auth & Crypto** | bcrypt cost 12 + SHA-256 de tokens + Ed25519 | bcrypt 0.16, ed25519-dalek 2 | Sesiones revocables, manifiestos firmados |
| **Testing & QA** | cargo test + Vitest | Rust 1.100, Vitest 5 | Núcleo sin GUI, backend con SQLite real, frontend |

---

## 2. DIRECTORY & MODULE TOPOLOGY

> **Regla para `@builder`:** Prohibido crear archivos fuera de esta estructura sin actualizar primero este árbol.

```text
core/                          # Lógica forense sin dependencias GUI
├── src/hash.rs                # SHA-256/512/MD5 streaming
├── src/canonical.rs           # JSON canónico
├── src/custody.rs             # Cadena encadenada
├── src/lifecycle.rs           # Estados de evidencia
├── src/rbac.rs                # Roles/permisos
├── src/path.rs                # Política de rutas
├── src/process.rs             # Ejecución sin shell
├── src/manifest.rs            # Manifiesto de adquisición
└── src/signing.rs             # Ed25519
src-tauri/
├── migrations/                # 001 inicial, 002 sesiones, 003 integridad
├── src/acquisition/           # RAW/E01/AFF4, jobs, plataforma
├── src/commands/              # Comandos IPC con autorización
├── src/custody/               # Persistencia de cadenas
├── src/forensic/              # Adaptadores de análisis
├── src/reports/               # HTML/PDF
└── tests/                     # Integración con SQLite real
src/
├── components/                # UI y componentes forenses
├── pages/                     # Vistas
├── lib/api.ts                 # Contrato IPC sin mocks
├── lib/types.ts               # Tipos del contrato
└── stores/                    # Zustand
docs/                          # Documentación operativa y legal
.factory/                      # Gobierno SDD
```

---

## 3. DATA LAYER & SCHEMA CONTRACTS

### Entity: users

| Column | Type | Constraints | Security / Notes |
| :--- | :--- | :--- | :--- |
| `id` | TEXT | PRIMARY KEY | UUID |
| `username` | TEXT | UNIQUE, NOT NULL | Login |
| `password_hash` | TEXT | NOT NULL | bcrypt cost 12; nunca se serializa |
| `role` | TEXT | NOT NULL | `ADMINISTRATOR`…`READ_ONLY` |
| `is_active` | INTEGER | NOT NULL | Cuenta desactivada no puede autenticarse |
| `must_change_password` | INTEGER | NOT NULL | Fuerza rotación |
| `password_changed_at` | TEXT | NULL | Auditoría |

### Entity: cases

| Column | Type | Constraints | Security / Notes |
| :--- | :--- | :--- | :--- |
| `id` | TEXT | PRIMARY KEY | UUID |
| `case_number` | TEXT | UNIQUE | Referencia del caso |
| `examiner_id` | TEXT | FK users | Responsable |
| `created_by` | TEXT | NULL | Creador |
| `deleted_at` | TEXT | NULL | Borrado lógico |
| `legal_hold` | INTEGER | NOT NULL | Bloquea baja lógica |

### Entity: evidences

| Column | Type | Constraints | Security / Notes |
| :--- | :--- | :--- | :--- |
| `id` | TEXT | PRIMARY KEY | UUID |
| `case_id` | TEXT | FK cases | Aislamiento por caso |
| `sha256_hash` / `sha512_hash` / `md5_hash` | TEXT | NULL | MD5 solo compatibilidad |
| `status` | TEXT | NOT NULL | Ciclo de vida |
| `verification_status` | TEXT | NOT NULL | `VERIFIED`/`UNVERIFIED`/`FAILED` |
| `storage_path` | TEXT | NULL | Ruta canónica autorizada |
| `is_working_copy` / `parent_evidence_id` | INTEGER/TEXT | | Copia de trabajo vinculada |
| `deleted_at` / `legal_hold` | TEXT/INTEGER | | Baja lógica y retención |

### Entity: custody_events / case_audit_events

Columnas comunes: `event_id`, `case_id`, `evidence_id` (solo custodia),
`sequence`, `actor_id`, `action`, `timestamp_utc`, `reason`, `previous_hash`,
`current_hash`, `operation_id`, `tool_version`, `metadata_json`, `signature_json`.
Triggers `BEFORE UPDATE/DELETE` abortan la operación.

### Entity: acquisition_manifests / report_artifacts / auth_sessions

- Manifiestos: JSON canónico + hash + firma.
- Artefactos de informe: hashes finales fuera del documento.
- Sesiones: solo `token_hash` SHA-256; nunca el bearer.

---

## 4. API & SERVER CONTRACTS

Comandos Tauri relevantes (todos reciben `token` salvo auth/bootstrap):

| Command | Auth / Role | Input | Success | Errors |
| :--- | :--- | :--- | :--- | :--- |
| `bootstrap_status` | Público | — | `{ bootstrap_required }` | — |
| `bootstrap_administrator` | Público solo sin admin | credenciales | `{ user, token }` | validación / ya existe admin |
| `login` | Público (rate-limit lógico) | usuario/clave | `{ user, token }` | bloqueo, credenciales |
| `list_cases` | `READ_CASE` + pertenencia | — | `Case[]` | auth |
| `create_case` | `CREATE_CASE` | `NewCase` | `Case` | validación |
| `delete_case` | `SOFT_DELETE_CASE` | `caseId, reason` | `()` | legal hold |
| `add_evidence` | `REGISTER_EVIDENCE` | ruta/tipo | `Evidence` | ruta, hash |
| `start_disk_imaging` | `ACQUIRE_EVIDENCE` | evidencia/destino/formato | `AnalysisResult` | herramienta, espacio |
| `verify_evidence_integrity` | `VERIFY_CUSTODY` | evidencia | `EvidenceVerification` | ruta |
| `generate_report` | `EXPORT_REPORT` | caso/tipo | `Report` | ruta, plantilla |
| `verify_report_integrity` | `VERIFY_CUSTODY` | informe | estado y artefactos | manifiesto |
| `dashboard_metrics` | `READ_CASE` | — | métricas reales | auth |

No existen endpoints HTTP: la superficie es IPC local.

---

## 5. UI DESIGN SYSTEM (`@ui-artisan` CONTRACT)

- **Aesthetic Personality:** Precisión técnica, sobriedad, alta densidad, sin decoración engañosa.
- **Color Tokens:** `src/index.css` (`--bg-base`, `--bg-elevated`, `--text-primary`, `--primary`, estados semánticos).
- **Typography:** escala Tailwind (`text-heading`, `text-title`, `text-body`, `text-caption`), mono para hashes/rutas.
- **Mandatory Component Standards:**
  - Toda vista asíncrona muestra skeleton/empty/error.
  - Hashes y estados de verificación visibles, nunca ocultos.
  - Prohibidos porcentajes simulados y catálogos de técnicas no implementadas.
- **Responsiveness:** 375/768/1440; foco visible; etiquetas `htmlFor`.

---

## 6. SECURITY & INFRASTRUCTURE HARDENING

- **Authentication & Sessions:** token aleatorio 244 bits; SHA-256 en BD; expiración 8 h; revocación; bloqueo 5/15 min.
- **Authorization (Anti-IDOR):** toda operación sobre caso/evidencia comprueba rol + pertenencia; admin es la única excepción global.
- **Secrets:** sin credenciales por defecto; clave de firma fuera del repo/BD con permisos 0600.
- **Error Handling & Logging:** errores explícitos; análisis siempre termina en `completed`/`failed`; `env_logger`.
- **CSP:** `default-src 'self'`; sin `unsafe-eval`; `frame-ancestors 'none'`.
- **Path security:** canonicalización, rechazo de symlink en destino, allowlist de escritura, TOCTOU documentado.
- **External tools:** sin shell, ruta absoluta validada, timeout, salida limitada.

---

## 7. ARCHITECTURAL DECISION RECORDS (ADR) & CIRCUIT BREAKER LOG

- **ADR-001:** Separar `core/` sin Tauri para poder ejecutar pruebas forenses en CI/entornos sin GTK/WebKit.
- **ADR-002:** Migrar de división manual de SQL a `sqlx::migrate!` con checksums.
- **ADR-003:** Sustituir `custody_chain.evidence_id` como campo polivalente por `case_audit_events` y `custody_events`.
- **ADR-004:** RAW con doble pasada de hash; E01/AFF4 delegan verificación en herramienta y nunca se etiquetan como RAW.
- **ADR-005:** Sesiones con hash de token en lugar de token en claro.
- **ADR-006:** Frontend sin fallback mock; los comandos inexistentes se eliminan del contrato.
- **Circuit Breaker:** sin bloqueos 3/3 registrados en Iteration 1.

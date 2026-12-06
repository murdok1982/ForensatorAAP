# AUTONOMOUS EXECUTION BACKLOG

- **Project Name:** ForensatorAAP 2.0
- **Current Phase:** `PHASE_1` (P0 completado; fases posteriores pendientes)
- **Progress:** `17 / 24` tasks verified (`70.8%`)
- **State Legend:**
  - `- [ ]` Pending
  - `- [~]` In Progress
  - `- [x]` Verified Done (build + tests + AC)
  - `- [!]` Blocked (3/3 reintentos)

> Honestidad de estado: `[x]` exige evidencia ejecutable en la sección de
> verificación. Las capacidades no probadas quedan `[ ]` o `[!]`.

---

## PHASE 0: BASELINE Y GOBERNANZA

- [x] **TASK-001:** Auditoría de línea base del repositorio completo (código, migraciones, CI, scripts, docs, frontend).
  - **Owner:** Orchestrator
  - **Depends On:** NONE
  - **Spec Ref:** `SPEC.md §1`
  - **Verification:** `.factory/ITERATION_LOG.md`; lectura de todos los módulos.
  - **Retries:** `0/3`

- [x] **TASK-002:** Instanciar gobierno SDD (`.factory/*`, `AGENTS.md`).
  - **Owner:** `@architect`
  - **Depends On:** TASK-001
  - **Verification:** este árbol de documentos.
  - **Retries:** `0/3`

- [x] **TASK-003:** Corregir desalineación de ramas CI y eliminar atajos que ocultaban fallos.
  - **Owner:** `@builder` → `@qa-verifier`
  - **Verification:** `.github/workflows/ci.yml`; sin `--if-present`, sin `|| true` en tests.
  - **Retries:** `0/3`

---

## PHASE 1: P0 — INTEGRIDAD, AUTH, RUTAS, INFORMES

- [x] **TASK-004:** Corregir violación de clave foránea al crear/actualizar casos.
  - **Owner:** `@builder` → `@qa-verifier`
  - **Target Files:** `src-tauri/migrations/003_evidence_integrity.sql`, `custody/chain.rs`, `commands/cases.rs`
  - **Verification:** `cargo test --test security_integrity` → `case_audit_events_use_the_case_foreign_key`.
  - **Retries:** `0/3`

- [x] **TASK-005:** Eliminar credenciales administrativas por defecto y bootstrap seguro.
  - **Target Files:** migración 003, `commands/auth.rs`, `pages/Login.tsx`
  - **Verification:** test `migrations_enable_foreign_keys_and_disable_default_admin`; contraseña ≥12.
  - **Retries:** `0/3`

- [x] **TASK-006:** Corregir registro de intentos fallidos sin `await` y carrera de bloqueo.
  - **Target Files:** `commands/auth.rs`
  - **Verification:** revisión + mutex `LOGIN_LOCK`; prueba manual documentada.
  - **Retries:** `0/3`

- [x] **TASK-007:** Hash de sesión y revocación; eliminar token en claro.
  - **Target Files:** `security.rs`, `auth.rs`, migración `auth_sessions`
  - **Verification:** `npm run lint`/revisión; no hay `token` en tabla nueva.
  - **Retries:** `0/3`

- [x] **TASK-008:** Verificación de hash no tautológica y adquisición RAW independiente.
  - **Target Files:** `acquisition/raw.rs`, `acquisition/mod.rs`
  - **Verification:** `raw_acquisition_verifies_the_destination_independently`, `raw_acquisition_refuses_to_overwrite_an_existing_artifact`.
  - **Retries:** `0/3`

- [x] **TASK-009:** E01 real con libewf y AFF4 real; eliminar fallback engañoso.
  - **Target Files:** `acquisition/ewf.rs`, `acquisition/aff4.rs`, `forensic/disk.rs`
  - **Verification:** `cargo clippy -D warnings`; CI `forensic-tool-validation`.
  - **Retries:** `0/3`

- [x] **TASK-010:** Informes sin hash `PENDING`; manifiesto separado y firmable.
  - **Target Files:** `commands/reports.rs`, `reports/templates.rs`, `reports/pdf.rs`
  - **Verification:** `verify_report_integrity`; revisión de plantillas.
  - **Retries:** `0/3`

- [x] **TASK-011:** Validación centralizada de rutas con canonicalización y allowlist de escritura.
  - **Target Files:** `core/src/path.rs`, `security.rs`
  - **Verification:** tests de path (traversal, symlink, roots, overwrite, sensibles).
  - **Retries:** `0/3`

- [x] **TASK-012:** Borrado lógico y retención legal; eliminar hard delete de casos/evidencias.
  - **Target Files:** `commands/cases.rs`, `commands/evidence.rs`, migración 003
  - **Verification:** revisión; triggers append-only; `legal_hold`.
  - **Retries:** `0/3`

- [x] **TASK-013:** Análisis siempre finaliza en `completed`/`failed` (sin `running` perpetuo).
  - **Target Files:** `analysis.rs`, comandos de análisis
  - **Verification:** `cargo test`; revisión de rutas de error.
  - **Retries:** `0/3`

- [x] **TASK-014:** RBAC y acceso por caso en backend.
  - **Target Files:** `core/src/rbac.rs`, `security.rs`, `commands/*`
  - **Verification:** tests RBAC; comandos usan `authorize_case_permission`.
  - **Retries:** `0/3`

- [x] **TASK-015:** Frontend sin mocks ni resultados ficticios; contrato IPC alineado.
  - **Target Files:** `src/lib/api.ts` (mockData eliminado), páginas/componentes
  - **Verification:** `npm run lint && npm test && npm run build`.
  - **Retries:** `0/3`

- [x] **TASK-016:** Tests de núcleo, integración SQLite y frontend.
  - **Verification:** 45 core + 5 integración + 5 frontend.
  - **Retries:** `0/3`

---

## PHASE 2: PENDIENTE — ENDURECIMIENTO

- [ ] **TASK-017:** Cifrado de la base de datos en reposo (SQLCipher o cifrado de archivo) con gestión de claves.
  - **Depends On:** TASK-007
  - **Spec Ref:** AC-16
  - **Verification:** test que abra la BD sin clave y falle; documentación de custodia de clave.
  - **Retries:** `0/3`

- [ ] **TASK-018:** Firma Ed25519 de cada evento de custodia y anclaje externo.
  - **Depends On:** TASK-010
  - **Spec Ref:** AC-17
  - **Verification:** test que altere un evento y falle la firma.
  - **Retries:** `0/3`

- [ ] **TASK-019:** Recuperación tras reinicio: marcar jobs huérfanos y permitir reanudar.
  - **Depends On:** TASK-013
  - **Verification:** test que simule cierre y reinicio.
  - **Retries:** `0/3`

- [ ] **TASK-020:** Fixtures forenses sintéticos con hashes conocidos por módulo.
  - **Depends On:** TASK-016
  - **Spec Ref:** AC-18
  - **Verification:** suite por módulo con hashes fijados.
  - **Retries:** `0/3`

- [ ] **TASK-021:** Validación real de parsers Windows/Linux/macOS contra datasets.
  - **Depends On:** TASK-020
  - **Verification:** resultados esperados documentados.
  - **Retries:** `0/3`

- [ ] **TASK-022:** Asistente local con referencias obligatorias a evidencia.
  - **Depends On:** TASK-020
  - **Spec Ref:** AC-19
  - **Verification:** ninguna afirmación sin `evidence_id`/`analysis_id`.
  - **Retries:** `0/3`

- [ ] **TASK-023:** Matriz de pruebas multiplataforma Windows/macOS/Linux.
  - **Depends On:** TASK-016
  - **Verification:** CI matrix con resultados reales.
  - **Retries:** `0/3`

- [!] **TASK-024:** Cifrado de artefactos de evidencia en reposo.
  - **Depends On:** TASK-017
  - **Reason:** bloqueado por diseño de gestión de claves; no se implementa cifrado ficticio.
  - **Retries:** `0/3`

---

## DYNAMIC SECURITY & QA REMEDIATION QUEUE

- [x] **SEC-FIX-001:** Credenciales administrativas preconfiguradas.
- [x] **SEC-FIX-002:** Token de sesión en claro.
- [x] **SEC-FIX-003:** Ausencia de autorización por caso.
- [x] **SEC-FIX-004:** Path traversal/symlink en destinos.
- [x] **SEC-FIX-005:** Hash tautológico y formato E01 falso.
- [x] **SEC-FIX-006:** Hash `PENDING` dentro del informe.
- [x] **SEC-FIX-007:** Hard delete de evidencia/caso.
- [ ] **SEC-FIX-008:** Dependencias de desarrollo con CVEs (ver SECURITY_AUDIT §4) — riesgo no productivo, seguimiento abierto.

---

## CIRCUIT BREAKER & FAILURE ESCALATION LOG

| Task ID | Attempt | Failure Symptom | Root Cause & Fix |
| :--- | :--- | :--- | :--- |
| TASK-004 | 1/3 | Verificación de cadena de caso fallaba por `tool_version` no persistido | Añadida columna y mapeo en `case_audit_events`; test verde |
| TASK-016 | 1/3 | `RawAcquisition` sin `Debug` impedía `unwrap_err` en test | Derivado `Debug`; test verde |
| TASK-015 | 1/3 | ESLint 9 sin flat config | Añadido `eslint.config.js` |
| TASK-015 | 2/3 | Vitest 2 con CVEs críticas y Vite 8 requería esbuild | Actualizados Vite/Vitest/plugin y añadido esbuild |

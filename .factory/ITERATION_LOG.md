# ITERATION LOG

## Iteration 0 — Baseline audit

**Fecha:** 2026-12-06

Acciones:

- Inventario de 115 archivos versionados: 50 en `src-tauri`, 36 en `src`.
- Lectura de migraciones, comandos, módulos forenses, frontend, CI, scripts y docs.
- Detección de 14 defectos P0 (FK, credenciales, lockout, hash tautológico,
  E01 falso, `PENDING`, IDOR, hard delete, jobs `running`, tests ausentes, CI
  desalineada, instalación no portable, cifrado inexistente, custodia alterable).
- Verificación de entorno: sin `node`, sin `pkg-config`; se preparó un sysroot
  local no versionado para compilar Tauri y un Node portátil para el frontend.

Resultado: `.factory/SPEC.md`, `ARCHITECTURE.md`, `TASKS.md`,
`SECURITY_AUDIT.md`, `TEST_STRATEGY.md`, `FORENSIC_VALIDATION.md`,
`DATA_MODEL.md`, `THREAT_MODEL.md`.

## Iteration 1 — P0 remediation

**Fecha:** 2026-12-06

Cambios:

1. Nuevo crate `core/` sin GUI con hash, JSON canónico, custodia, lifecycle,
   RBAC, rutas, proceso, manifiesto y Ed25519.
2. Migración `003_evidence_integrity.sql` con roles, soft delete, ciclo de vida,
   `case_members`, cadenas separadas, manifiestos, sesiones hasheadas, alertas,
   `security_events` y triggers append-only.
3. Autenticación reescrita: bootstrap, bloqueo con mutex, bcrypt 12, token
   hasheado, revocación, cambio de contraseña, eventos.
4. Custodia reescrita con serialización canónica y mutex de escritura.
5. Adquisición RAW/E01/AFF4 con manifiestos, detección dinámica del disco de
   sistema, espacio libre, no sobrescritura y jobs cancelables.
6. Informes con manifiesto separado, firma opcional y verificación.
7. Frontend sin mocks, contrato IPC alineado, login con bootstrap, dashboard con
   métricas reales, catálogo solo de técnicas implementadas.
8. CI corregida (rama `master`, sin atajos), Vitest, ESLint 9 flat config.
9. Documentación y licencia.

Verificación:

- `cargo test core`: 45 OK.
- `cargo test src-tauri --all-targets`: 7 OK (2 PDF + 5 integración).
- `cargo clippy -D warnings`: OK.
- `npm run lint`: OK.
- `npm test`: 5 OK.
- `npm run build`: OK.
- `npm audit --omit=dev`: 0 vulnerabilidades.

Limitaciones abiertas: cifrado en reposo, firma por evento, recuperación tras
reinicio, datasets forenses, matriz multiplataforma.

## Próxima iteración

Iteration 2: cifrado en reposo + firma por evento + fixtures sintéticos.

# TESTING

## Comandos

```bash
# Núcleo sin GUI
cargo fmt --manifest-path core/Cargo.toml -- --check
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path core/Cargo.toml

# Backend con SQLite real
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --all-targets

# Frontend
npm run lint
npm test
npx tsc --noEmit
npm run build
npm run audit:prod
```

## Tests actuales

| Archivo | Qué demuestra |
| :--- | :--- |
| `core/src/hash.rs` | Vectores SHA-256/MD5, streaming, referencia ausente nunca coincide |
| `core/src/canonical.rs` | Determinismo, orden de claves, rechazo de floats |
| `core/src/custody.rs` | Alteración, borrado, reordenación, cadena vacía |
| `core/src/lifecycle.rs` | Transiciones válidas e inválidas, motivo obligatorio |
| `core/src/rbac.rs` | Permisos por rol y pertenencia |
| `core/src/path.rs` | Roots, traversal, symlink, overwrite, sensibles |
| `core/src/process.rs` | Sin shell, timeout, límite de salida, ejecutable |
| `core/src/signing.rs` | Ed25519, corrupción, permisos 0600 |
| `core/src/manifest.rs` | Clasificación VERIFIED/UNVERIFIED/FAILED, firma |
| `src-tauri/tests/security_integrity.rs` | Migraciones, FK, triggers, RAW, no overwrite |
| `src-tauri/src/reports/pdf.rs` | Estructura PDF y escapado de texto |
| `src/lib/utils.test.ts` | Utilidades de presentación |

## Tests negativos cubiertos

- Hash incorrecto / referencia ausente.
- Cadena alterada, borrada o reordenada.
- Ruta fuera de roots, traversal, symlink, overwrite.
- Disco de sistema (revisión y función).
- Herramienta ausente (error explícito).
- Timeout de proceso.

## No cubierto todavía

- Corte de energía durante adquisición.
- Base de datos bloqueada.
- Fixtures de memoria/PCAP/firmware/OS.
- Pruebas de UI E2E.
- Windows/macOS.

## CI

`.github/workflows/ci.yml` ejecuta frontend, core, backend, herramientas,
auditoría de producción y build multiplataforma. No usa `--if-present` ni `|| true`
en pasos de prueba.

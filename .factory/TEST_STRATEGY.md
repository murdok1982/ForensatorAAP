# TEST STRATEGY

## Objetivo

Demostrar con ejecución real que las garantías forenses declaradas se cumplen y
que los modos de fallo son explícitos.

## Capas

| Capa | Herramienta | Alcance | Comando |
| :--- | :--- | :--- | :--- |
| Núcleo | `cargo test` | hashes, JSON canónico, custodia, RBAC, rutas, proceso, firmas, manifiesto | `cargo test --manifest-path core/Cargo.toml` |
| Backend | `cargo test` | migraciones, FK, triggers append-only, adquisición RAW | `cargo test --manifest-path src-tauri/Cargo.toml --all-targets` |
| Estático Rust | `cargo fmt`, `cargo clippy -D warnings` | formato y lints | ver CI |
| Frontend | Vitest | utilidades y contrato de presentación | `npm test` |
| Estático TS | `tsc --noEmit`, ESLint | tipos y reglas | `npm run lint` |
| Build | Vite + Tauri | bundle real | `npm run build`, CI matrix |
| Dependencias | `npm audit --omit=dev`, `cargo audit` | producción | CI |
| Herramientas | `ewfacquire`/`ewfverify` | E01 real | CI `forensic-tool-validation` |

## Reglas

1. Un AC sin test o comando reproducible no se marca `[x]`.
2. Los tests de integración usan SQLite real y la ruta de migración de producción.
3. No se usa `|| true` para ocultar fallos.
4. Los tests que dependen de una herramienta externa fallan de forma explícita si
   falta; no se omiten silenciosamente salvo que el propio test lo declare.
5. Los datos de prueba son sintéticos y con hashes conocidos.

## Cobertura actual (Iteration 1)

- `core`: 45 tests.
- `src-tauri/tests/security_integrity.rs`: 5 tests.
- `src/lib/utils.test.ts`: 5 tests.

## Brechas

- Sin tests de UI DOM/E2E (no hay Playwright instalado).
- Sin fixtures de memoria, PCAP, firmware ni artefactos de SO.
- Sin pruebas en Windows/macOS en esta estación.
- Sin prueba de caída/reinicio durante adquisición.

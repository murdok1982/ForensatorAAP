# CONTRIBUTING

## Antes de programar

1. Lea `AGENTS.md` y `.factory/SPEC.md`.
2. Compruebe que la tarea está en `.factory/TASKS.md`.
3. Para cambios forenses, documente el método y la verificación.

## Reglas

- Sin placeholders (`TODO`, `FIXME`, datos mock) en rutas de producción.
- Sin shell dinámico.
- Sin credenciales ni claves en el repositorio.
- Sin hard delete de evidencia/custodia.
- Sin afirmaciones de certificación.
- Todo cambio incluye tests y documentación.

## Proceso

```bash
cargo fmt --manifest-path core/Cargo.toml
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path core/Cargo.toml

cargo fmt --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --all-targets

npm run lint && npm test && npm run build && npm run audit:prod
```

## Commits

- Atómicos y con propósito.
- Mensaje en imperativo: `fix: ...`, `feat: ...`, `docs: ...`, `test: ...`.
- No mezclar refactor masivo con corrección funcional.

## Pull requests

Incluya:

- Qué problema resuelve.
- Evidencia de prueba (comandos y salida).
- Riesgos y limitaciones.
- Actualización de `.factory/TASKS.md` y documentación.

## Licencia

Al contribuir acepta que su aportación se distribuye bajo Apache-2.0.

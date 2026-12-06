# AGENTS.md — ForensatorAAP 2.0

## Misión

Mantener una estación forense local cuyo núcleo de integridad sea demostrable
con pruebas. **Evidence first. Integrity always.**

## Reglas no negociables

1. No modificar ni sobrescribir evidencia original.
2. No declarar verificado lo que no tenga comparación independiente.
3. No introducir datos simulados en rutas de producción ni en la UI.
4. No usar shell dinámico para herramientas externas.
5. No añadir credenciales por defecto.
6. No hacer hard delete de casos, evidencias ni eventos de custodia.
7. No afirmar certificación, homologación o admisibilidad judicial.
8. No añadir telemetría ni enviar evidencia a servicios externos.
9. Toda operación sensible requiere rol + pertenencia al caso.
10. Toda funcionalidad nueva debe incluir pruebas y documentación.

## Estado de una tarea

`PLANNED → IN_PROGRESS → IMPLEMENTED → TESTED → VERIFIED`

- `IMPLEMENTED`: el código existe y compila.
- `TESTED`: hay pruebas ejecutadas.
- `VERIFIED`: pruebas verdes + build + documentación + revisión de seguridad.

Una funcionalidad sin pruebas nunca es `VERIFIED`.

## Flujo de trabajo

1. Leer `.factory/SPEC.md`, `.factory/TASKS.md` y `.factory/SECURITY_AUDIT.md`.
2. Elegir la tarea pendiente de mayor prioridad.
3. Implementar cambios pequeños y atómicos.
4. Ejecutar:

```bash
cargo fmt --manifest-path core/Cargo.toml -- --check
cargo clippy --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path core/Cargo.toml

cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --all-targets

npm run lint
npm test
npm run build
npm run audit:prod
```

5. Actualizar `TASKS.md`, `ITERATION_LOG.md` y, si aplica, `SECURITY_AUDIT.md`.
6. Commit atómico con mensaje descriptivo.

## Zonas prohibidas

- `core/src/hash.rs`: no relajar la comparación independiente.
- `core/src/custody.rs`: no eliminar la comprobación de secuencia.
- `src-tauri/migrations/`: no editar migraciones aplicadas.
- `src/lib/api.ts`: no reintroducir mocks.
- `src-tauri/src/acquisition/`: no etiquetar un RAW como E01/AFF4.
- `README.md`: no reintroducir "CERTIFIED", "COMPLIANT", "ADMISSIBLE".

## Herramientas externas

Cada adaptador debe:

- resolver una ruta absoluta validada;
- usar argumentos separados (sin shell);
- aplicar timeout y límite de salida;
- devolver error explícito si falta la herramienta;
- registrar versión y limitaciones en el manifiesto.

## Documentación obligatoria por cambio

- Qué se cambió.
- Por qué.
- Cómo se verificó (comando y resultado).
- Limitaciones nuevas o residuales.

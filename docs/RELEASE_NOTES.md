# RELEASE NOTES

## 0.2.0 — Iteration 1 (P0 remediation)

### Integridad

- Nuevo crate `core` con hashes streaming, JSON canónico, custodia, lifecycle,
  RBAC, rutas, proceso, manifiestos y Ed25519.
- RAW con verificación independiente en segunda pasada.
- E01 real con `ewfacquire`/`ewfverify`; AFF4 real con `aff4imager`/verificador
  opcional. Nunca se etiqueta un RAW como E01.
- Informes con manifiesto separado y firma opcional; eliminado el hash `PENDING`.

### Seguridad

- Eliminadas credenciales administrativas por defecto; bootstrap seguro.
- Sesiones con token hasheado y revocación; bloqueo de fuerza bruta con `await`.
- RBAC + pertenencia a caso; soft delete con retención legal.
- Validación centralizada de rutas y ejecución de herramientas sin shell.
- Migraciones versionadas con checksums y triggers append-only.

### Interfaz

- Eliminado el fallback de datos simulados.
- Contrato IPC alineado con comandos reales.
- Login con alta de administrador.
- Dashboard con métricas reales; catálogo solo de técnicas implementadas.
- Estados de error/empty explícitos; acciones no implementadas se declaran.

### Calidad

- 45 tests de núcleo, 7 de backend (2 PDF + 5 integración) y 5 de frontend.
- ESLint 9 flat config, Vitest, Vite 8.
- CI corregida para la rama `master`, auditoría de producción y build matrix.

### Limitaciones conocidas

- SQLite sin cifrar en reposo.
- Firma por evento y anclaje externo pendientes.
- Parsers sin validación con datasets.
- Recuperación tras reinicio pendiente.
- Sin pruebas en Windows/macOS en esta estación.

### Cambios incompatibles

- Se elimina `mockData` y varias APIs de UI sin backend.
- `delete_case`/`delete_evidence` requieren `reason` y son baja lógica.
- La base de datos se ubica en el directorio de datos de la app.
- Migración 003 desactiva la cuenta `admin` sembrada.

# SECURITY

## Modelo

Aplicación de escritorio local. Superficie: IPC de Tauri, sistema de archivos,
SQLite y herramientas externas. No hay servidor HTTP ni telemetría.

## Autenticación

- Sin credenciales por defecto; el verificador bcrypt público de la migración inicial fue destruido.
- Bootstrap solo si no existe administrador activo.
- bcrypt cost 12.
- Token aleatorio de 244 bits; en BD solo SHA-256.
- Expiración 8 h; revocación en logout y cambio de contraseña.
- Bloqueo: 5 fallos en 15 minutos.
- Los intentos se registran con `await` bajo mutex para evitar carreras.

## Autorización

Roles: `ADMINISTRATOR`, `SUPERVISOR`, `EXAMINER`, `ANALYST`, `AUDITOR`,
`READ_ONLY`. Permisos en `core/src/rbac.rs`.

Regla: rol autorizado **y** pertenencia al caso (`case_members` o propietario).
Solo el administrador tiene visibilidad global.

## Rutas

- Canonicalización obligatoria; rutas relativas rechazadas.
- `..` rechazado antes de canonicalizar.
- Escrituras solo en raíces autorizadas; destino symlink rechazado.
- Artefactos sensibles requieren permiso explícito; no se bloquean por nombre de
  forma indiscriminada.
- TOCTOU residual documentado (VULN-010).

## Herramientas externas

- Sin shell; argumentos separados.
- Ejecutable absoluto validado y ejecutable.
- Timeout y límite de salida.
- Error explícito si falta la herramienta.
- La versión se registra cuando la herramienta la reporta.

## Custodia

- Hash chain por evidencia y por caso.
- Secuencia monotónica y `UNIQUE`.
- Triggers append-only.
- Detección de alteración, borrado y reordenación.
- Limitación: un atacante con escritura en SQLite puede reescribir toda la
  cadena; los manifiestos firmados permiten anclar el head.

## Secretos

- Clave Ed25519 fuera del repo y de la BD; permisos 0600; sin overwrite.
- `.gitignore` excluye claves, evidencia y bases de datos.
- No se usa keychain/TPM todavía.

## Dependencias

- Producción: `npm audit --omit=dev --audit-level=high` debe estar limpio.
- Rust: `cargo audit` en CI.
- Desarrollo: hay CVEs transitivas en ESLint/autoprefixer (VULN-009); no se
  incluyen en el binario, pero se actualizan cuando hay versión compatible.

## Reporte de vulnerabilidades

Abra un issue privado o contacte al mantenedor. Incluya impacto, reproducción y
versión. No publique evidencia real.

# ADR-0002: Migraciones versionadas con checksums

## Contexto
El runner anterior dividía SQL por `;`, rompía triggers y no registraba versiones.

## Decisión
Usar `sqlx::migrate!` con archivos `NNN_descripcion.sql` y checksums.

## Consecuencias
- No se edita una migración ya aplicada.
- Los triggers con `BEGIN…END` funcionan.
- Las migraciones nuevas son aditivas y transaccionales.

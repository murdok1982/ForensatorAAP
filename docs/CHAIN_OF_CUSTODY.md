# CHAIN OF CUSTODY

## Estructura de un evento

- `event_id`, `case_id`, `evidence_id` (custodia) o solo `case_id` (auditoría).
- `sequence` por entidad.
- `actor_id`, `action`, `timestamp_utc`, `location`, `reason`.
- `previous_hash`, `current_hash`.
- `operation_id`, `tool_version`, `metadata_json`.
- `signature_json` (reservado; firma por evento pendiente).

## Serialización

El hash se calcula sobre JSON canónico con claves ordenadas y sin floats. Incluye
todos los campos excepto `current_hash` y `signature`.

## Verificación

Se comprueba:

1. Secuencia 1..N sin huecos.
2. `previous_hash` enlaza con el evento anterior.
3. `current_hash` recalculado coincide.
4. IDs de evento únicos.

Cualquier fallo devuelve `valid: false` con errores concretos. Los informes
incluyen el head hash de cada cadena.

## Concurrencia

Las escrituras se serializan con un mutex de proceso y leen la última secuencia
dentro de la sección crítica. La base usa WAL, `busy_timeout` y FK activas.

## Tamper evidence vs inmutabilidad

- **Tamper-evident:** la alteración es detectable.
- **Tamper-resistant:** requiere almacenamiento con control de acceso y backups.
- **Inmutable/WORM:** no implementado.

No se usa el término "blockchain".

## Anclaje

El manifiesto de adquisición y el de informe pueden firmarse con Ed25519. Guarde
el manifiesto y su firma fuera del equipo para anclar el head. La firma por
evento y el anclaje externo automático están pendientes.

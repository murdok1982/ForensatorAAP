# EVIDENCE LIFECYCLE

Estados: `RECEIVED`, `REGISTERED`, `ACQUIRING`, `ACQUIRED`, `SEALED`,
`WORKING_COPY_CREATED`, `ANALYZING`, `ANALYZED`, `EXPORTED`, `ARCHIVED`,
`QUARANTINED`.

## Transiciones permitidas

| Desde | Hacia |
| :--- | :--- |
| RECEIVED | REGISTERED, QUARANTINED, ARCHIVED |
| REGISTERED | ACQUIRING, SEALED, QUARANTINED, ARCHIVED |
| ACQUIRING | ACQUIRED, REGISTERED, QUARANTINED |
| ACQUIRED | SEALED, WORKING_COPY_CREATED, QUARANTINED |
| SEALED | WORKING_COPY_CREATED, EXPORTED, ARCHIVED, QUARANTINED |
| WORKING_COPY_CREATED | ANALYZING, ARCHIVED, QUARANTINED |
| ANALYZING | ANALYZED, QUARANTINED |
| ANALYZED | EXPORTED, WORKING_COPY_CREATED, ARCHIVED, QUARANTINED |
| EXPORTED | ARCHIVED, WORKING_COPY_CREATED, QUARANTINED |
| ARCHIVED | QUARANTINED |
| QUARANTINED | ARCHIVED |

Cada transición exige actor, timestamp UTC, motivo, operación y estado previo.
El sellado (`SEALED`) recalcula el hash y falla si no coincide con el registrado.

## Original vs copia de trabajo

- El original registrado no se sobrescribe.
- Los análisis se ejecutan sobre la ruta registrada; para trabajo intensivo se
  debe crear una copia de trabajo y analizarla.
- Las imágenes adquiridas se registran como artefactos derivados en
  `acquisition_manifests`; no sustituyen el hash del original.

## Baja lógica

`deleted_at` oculta el elemento de las listas y conserva la auditoría.
`legal_hold` bloquea la baja. No existe hard delete.

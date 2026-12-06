# ADR-0003: Separar auditoría de caso y custodia de evidencia

## Contexto
`custody_chain.evidence_id` almacenaba IDs de caso, violando su FK y mezclando
entidades.

## Decisión
Dos tablas: `case_audit_events` (caso) y `custody_events` (evidencia), cada una
con su secuencia y hash chain.

## Consecuencias
- FK correctas.
- Consultas y verificación independientes.
- Migración de datos históricos pendiente si existieran.

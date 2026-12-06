# ADR-0004: Verificación RAW con doble pasada

## Contexto
El código original calculaba el hash del destino y lo comparaba consigo mismo.

## Decisión
Hashear el flujo leído durante la copia y recalcular el hash del destino en una
segunda pasada. Si no coinciden, fallar.

## Consecuencias
- Coste de I/O duplicado.
- Verificación real de la copia.
- Para dispositivos vivos se registra la limitación de origen cambiante.

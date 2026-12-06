# FORENSIC VALIDATION

## Qué está validado y cómo

| Capacidad | Evidencia | Nivel |
| :--- | :--- | :--- |
| SHA-256/SHA-512/MD5 correctos | Vectores conocidos + comparación streaming/memoria (`core/src/hash.rs`) | Unidad |
| Serialización determinista | Tests de orden de claves y rechazo de floats (`canonical.rs`) | Unidad |
| Cadena de custodia detecta alteración/borrado/reordenación | 5 tests (`custody.rs`) | Unidad |
| Migraciones y FK | Test con SQLite real (`security_integrity.rs`) | Integración |
| Triggers append-only | UPDATE/DELETE rechazados (test) | Integración |
| Adquisición RAW íntegra | Copia + segunda pasada de hash + comparación (test) | Integración |
| No sobrescritura | Test con destino existente | Integración |
| Firma Ed25519 | Firma/verificación y detección de manipulación | Unidad |
| E01 real | Solo CI con `ewfacquire`/`ewfverify`; no ejecutado en esta estación | CI |
| AFF4 real | Requiere `aff4imager`; sin verificador se marca `UNVERIFIED` | No validado aquí |
| Parsers de artefactos | Sin datasets de referencia | **No validado** |
| Volatility | Sin dump ni perfil | **No validado** |
| Móvil | Sin dispositivos ni autorización | **No validado** |

## Regla de lenguaje

- Una salida de herramienta es "resultado del parser", no "hallazgo confirmado".
- Un indicador aislado no demuestra acción maliciosa.
- Un test verde de unidad no valida el parser completo ni el dataset real.

## Próximos pasos obligatorios

1. Fixtures sintéticos con hashes publicados (RAW ext4/NTFS, EVTX, journald,
   PCAP, SQLite de navegador).
2. Validación de E01/AFF4 en CI con contenedores creados y verificados.
3. Ejecución de la suite en Windows y macOS antes de declarar soporte.
4. Documentar cada parser con entradas, salidas y limitaciones conocidas.

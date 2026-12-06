# COMPLIANCE MATRIX (INFORMATIVA)

> **No es una declaración de conformidad.** La correspondencia es orientativa y
> no ha sido evaluada por un organismo independiente. No usar "CERTIFIED",
> "COMPLIANT" ni "COURT ADMISSIBLE" en materiales del proyecto.

| Referencia | Requisito/recomendación | Implementación | Evidencia | Limitación | Estado |
| :--- | :--- | :--- | :--- | :--- | :--- |
| ISO/IEC 27037 | Preservar evidencia digital y su integridad | Hash al registrar y verificación posterior | `core/src/hash.rs`, `verify_evidence_integrity` | Sin cifrado en reposo | Parcial |
| ISO/IEC 27037 | Documentar adquisición | Manifiesto canónico | `core/src/manifest.rs`, `acquisition_manifests` | Firma opcional | Parcial |
| ISO/IEC 27037 | Cadena de custodia | Eventos encadenados y append-only | `custody_events`, tests | Tamper-evident, no WORM | Parcial |
| ISO/IEC 27041 | Métodos validados y reproducibles | Tests de núcleo y adquisición RAW | 50 tests | Parsers sin datasets | Parcial |
| ISO/IEC 27042 | Análisis defendible y trazable | Análisis con `analysis_id`, evidencia y errores | `analyses`, custodia | Sin validación de parsers | Parcial |
| ISO/IEC 27043 | Proceso de investigación | Ciclo de vida y auditoría | `lifecycle.rs`, `.factory/SPEC.md` | Sin flujo de cierre formal | Parcial |
| NIST SP 800-86 | Integrar técnicas forenses | Adaptadores y registro de herramientas | `src/forensic/`, `docs/TOOL_VALIDATION.md` | Cobertura desigual | Parcial |
| NIST SP 800-101 | Directrices móviles | ADB/libimobiledevice; extracción lógica | `forensic/mobile.rs` | No física | Parcial |
| SWGDE (guías aplicables) | Documentar herramientas y limitaciones | Manifiestos con limitaciones | `known_limitations` | Sin auditoría formal | Informativo |

## Qué falta para aspirar a conformidad

1. Validación independiente de métodos y herramientas.
2. Datasets de referencia y resultados esperados por módulo.
3. Gestión de claves y cifrado en reposo.
4. Pruebas multiplataforma documentadas.
5. Auditoría externa y dictamen legal.

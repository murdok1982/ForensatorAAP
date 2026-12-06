# LIMITATIONS

## Integridad y custodia

- La cadena es **tamper-evident**, no inmutable. Un atacante con escritura en
  SQLite puede reescribir la historia completa; el anclaje en manifiestos firmados
  externos es la defensa prevista.
- La firma por evento individual está pendiente; hoy se firman manifiestos.
- No hay WORM ni almacenamiento inmutable.
- El head de cadena no se ancla automáticamente en un servicio externo (no se
  envía evidencia a la nube).

## Cifrado

- SQLite no está cifrado en reposo.
- No hay integración con keychain, TPM o HSM.
- Los artefactos de evidencia no se cifran.

## Adquisición

- E01 depende de libewf; la cancelación no interrumpe `ewfacquire` de forma fiable.
- AFF4 depende de `aff4imager`; sin verificador el resultado es `UNVERIFIED`.
- La detección del disco de sistema es sólida en Linux; en Windows/macOS devuelve
  "no concluyente" y el manifiesto registra la limitación.
- La adquisición de dispositivos vivos no es un estado congelado.
- Memoria y móvil no son reproducibles byte a byte.

## Análisis

- Los parsers no están validados contra datasets de referencia completos.
- Volatility requiere perfil/símbolos correctos; los conteos no son hallazgos.
- La extracción móvil es lógica.
- Un indicador antiforense no demuestra intención maliciosa.
- La correlación temporal no corrige zonas horarias ambiguas.

## Plataforma y UI

- Soporte probado solo en Linux (entorno de desarrollo indicado).
- Sin pruebas E2E de interfaz.
- Algunas acciones USB se muestran como no implementadas en lugar de simularse.
- Las lecturas de análisis están limitadas por los permisos del SO; configure
  `FORENSATOR_READ_ROOTS` para restringirlas a directorios autorizados.
- El dashboard no agrega evidencia por tipo; muestra un estado vacío honesto.

## Operación

- No hay recuperación automática de jobs `running` tras un cierre abrupto.
- No hay backup/restore automatizado ni verificación de backups.
- No hay MFA.

## Legal

- No certificado, no homologado, no "court admissible".
- La cadena de custodia física y la autorización legal son responsabilidad del
  operador.

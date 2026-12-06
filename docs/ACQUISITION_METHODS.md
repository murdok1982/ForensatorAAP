# ACQUISITION METHODS

## RAW

1. Validar que el origen existe y no es el disco del sistema.
2. Comprobar espacio libre con margen de 64 MiB.
3. Crear el destino con `create_new` (nunca sobrescribe).
4. Copiar en bloques de 1 MiB calculando SHA-256/SHA-512/MD5 del flujo leído.
5. `fsync` del destino.
6. Releer el destino y recalcular SHA-256 en una segunda pasada.
7. Comparar ambos hashes. Si difieren, eliminar el artefacto y fallar.
8. Escribir manifiesto canónico y registrar custodia.

Limitaciones:

- Si el origen es un dispositivo vivo, el contenido puede cambiar; se comprueba
  tamaño/mtime y se añade una limitación al manifiesto.
- La cancelación elimina el archivo parcial.

## E01

1. Requerir `ewfacquire` y `ewfverify` (libewf).
2. Ejecutar `ewfacquire -u -f encase6 -c none …`.
3. Ejecutar `ewfverify -d sha256 <imagen>`.
4. `VERIFIED` solo si `ewfverify` termina con éxito.
5. Calcular además el SHA-256 del contenedor para el manifiesto.

Limitaciones:

- El hash del contenedor no es comparable con el hash del flujo original.
- La cancelación no interrumpe `ewfacquire` de forma fiable; se comprueba antes
  y después y se elimina el contenedor si se solicitó cancelar.
- No se presenta un RAW como E01.

## AFF4

1. Requerir `aff4imager`.
2. Crear el contenedor AFF4.
3. Calcular el SHA-256 del contenedor.
4. Si existe `aff4verify`, ejecutarlo. Si no, `UNVERIFIED` explícito.

Limitaciones:

- La disponibilidad y semántica de herramientas AFF4 varía por distribución.
- No se afirma verificación estructural si no se ejecutó un verificador.

## Memoria

- Adquisición y análisis son fases distintas.
- Se registra herramienta, versión, permisos, método, hash y limitaciones.
- Un volcado de memoria es intrínsecamente no reproducible byte a byte; se
  documenta en el manifiesto.

## Móvil

- Android: ADB; extracción lógica (sms, contactos, llamadas, fotos, apps).
- iOS: libimobiledevice; backup lógico.
- No se declara extracción física completa.
- Se registra consentimiento/autorización y alcance.

## Red

- Captura e importación separadas.
- Se registran interfaces, filtros, duración, herramienta y hash.
- No se captura tráfico sin operación autorizada.

## Firmware

- Identificación, hash, cabeceras, extracción y búsqueda de cadenas.
- El análisis con herramientas externas debe ejecutarse en entorno aislado
  cuando sea posible.

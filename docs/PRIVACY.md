# PRIVACY

## Datos tratados

- Evidencia digital y artefactos derivados.
- Metadatos de dispositivos y usuarios.
- Identidades de operadores (usuario, nombre, placa, agencia).
- Registros de auditoría y custodia.

## Principios

1. **Local por defecto:** no hay telemetría ni envío de evidencia a servicios
   externos.
2. **Minimización:** la UI muestra solo lo necesario; los datos personales
   (historial, cookies, mensajes) requieren acceso al caso.
3. **Finalidad:** investigación autorizada y respuesta a incidentes.
4. **Retención:** baja lógica y retención legal; no hay borrado destructivo.
5. **Acceso:** RBAC + pertenencia al caso.

## Riesgos

- La base de datos no está cifrada; un tercero con acceso al disco puede leerla.
- Los informes exportados contienen datos sensibles; su custodia es externa.
- Las herramientas forenses pueden generar copias temporales; revise los
  directorios de salida y su protección.

## Derechos y cumplimiento

El operador debe disponer de base legal para el tratamiento, informar a los
afectados cuando proceda y aplicar los plazos de conservación. Esta aplicación no
implementa por sí sola el cumplimiento del RGPD ni de normativas equivalentes.

## Contacto

Utilice el canal privado del repositorio para incidentes de privacidad.

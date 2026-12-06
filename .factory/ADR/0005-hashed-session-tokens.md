# ADR-0005: Tokens de sesión hasheados

## Contexto
La tabla `sessions` guardaba el bearer token en claro.

## Decisión
Guardar solo SHA-256(token) en `auth_sessions`; el token vive en memoria del
renderer y se presenta en cada comando.

## Consecuencias
- Una lectura de la BD no permite reutilizar sesiones.
- Requiere hashear en cada validación.
- Persistencia entre reinicios no implementada (el usuario vuelve a autenticarse).

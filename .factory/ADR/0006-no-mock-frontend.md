# ADR-0006: Eliminar el fallback de datos simulados

## Contexto
`api.ts` devolvía `mockData` fuera de Tauri, mostrando casos y hashes ficticios
como si fueran reales.

## Decisión
Eliminar `mockData`; fuera de Tauri toda llamada falla con un mensaje explícito.
Alinear los nombres de comandos y borrar funciones sin backend.

## Consecuencias
- El desarrollo en navegador requiere Tauri.
- Ninguna captura de UI puede confundirse con evidencia real.
- Los comandos inexistentes dejan de ser deuda oculta.

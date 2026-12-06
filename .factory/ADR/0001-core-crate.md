# ADR-0001: Núcleo forense separado de Tauri

## Contexto
La lógica de hashing, custodia y RBAC debe probarse en CI y en equipos sin
WebKitGTK/GTK.

## Decisión
Crear `core/` (crate `forensator-core`) sin dependencias de Tauri. `src-tauri`
lo consume por path.

## Consecuencias
- Tests rápidos y portables.
- Duplicación mínima de dependencias.
- La app no puede saltarse las reglas del core sin un cambio explícito.

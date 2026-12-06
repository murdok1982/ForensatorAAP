# PROJECT SPECIFICATION (SINGLE SOURCE OF TRUTH)

- **Project Name:** ForensatorAAP 2.0
- **Status:** `IN_PROGRESS` (Iteration 0/1 complete; later phases planned)
- **Target Stack:** Tauri 2 + Rust 2021 + SQLite/SQLx + React 18 + TypeScript + Vite + Tailwind
- **Last Updated By:** `@architect` / Orchestrator

---

## 1. SCOPE & BOUNDARIES

### 1.1 In-Scope (Entregables Obligatorios)
- Custodia e integridad de evidencia digital con hashes independientes.
- Adquisición RAW, E01 y AFF4 con verificación explícita.
- Ciclo de vida de evidencia y cadena de custodia encadenada.
- Autenticación sin credenciales por defecto, RBAC y acceso por caso.
- Validación centralizada de rutas y ejecución controlada de herramientas.
- Informes con manifiesto de integridad separado y firma Ed25519 opcional.
- Interfaz que muestra estado real, errores y limitaciones sin datos simulados.

### 1.2 Out-of-Scope (Exclusiones Explícitas)
- Certificación, homologación o declaración de admisibilidad judicial.
- Cifrado de SQLite en reposo (no implementado; no se anuncia).
- Almacenamiento WORM o inmutable físico.
- Extracción física completa de dispositivos móviles.
- Asistente de IA local (diseñado, no implementado).
- Soporte multiplataforma declarado sin pruebas por plataforma.

---

## 2. USER ROLES & ACCESS MATRIX

| Role | Description | Auth Required | Allowed Resources / Actions |
| :--- | :--- | :--- | :--- |
| `ADMINISTRATOR` | Administración global | Sí (sesión) | Todo, usuarios, claves, auditoría |
| `SUPERVISOR` | Supervisión de casos | Sí | Casos, evidencia, adquisición, informes, auditoría |
| `EXAMINER` | Examinador forense | Sí | Casos asignados, evidencia, adquisición, análisis, informes |
| `ANALYST` | Analista | Sí | Lectura y análisis de casos asignados |
| `AUDITOR` | Auditoría | Sí | Lectura, verificación de custodia, auditoría |
| `READ_ONLY` | Consulta | Sí | Lectura de casos asignados |

Ser autenticado **no** concede acceso a todos los casos. Solo `ADMINISTRATOR`
tiene visibilidad global.

---

## 3. FUNCTIONAL REQUIREMENTS & ACCEPTANCE CRITERIA

### Feature 1: Integridad de evidencia
- **REQ-01:** Registrar evidencia con SHA-256/SHA-512 y MD5 de compatibilidad.
  - [x] **AC-01:** Al registrar un archivo existente se calculan los tres hashes en streaming y se persisten.
    - *Verification Test:* `core/src/hash.rs` (vectores conocidos y streaming) + `src-tauri/tests/security_integrity.rs`.
  - [x] **AC-02:** Una ruta inexistente produce error explícito; no se registra evidencia vacía.
    - *Verification Test:* `security::authorize_read_path` + revisión de `add_evidence`.
  - [x] **AC-03:** La verificación posterior compara el hash recalculado con el registrado y devuelve `FAILED`/`UNVERIFIED` si no coincide o no puede comprobarse.
    - *Verification Test:* `core/src/hash.rs::missing_reference_never_matches`; comando `verify_evidence_integrity`.

### Feature 2: Adquisición
- **REQ-02:** Adquirir RAW/E01/AFF4 sin etiquetar formatos falsamente.
  - [x] **AC-04:** RAW compara el hash del flujo leído con el hash de una segunda pasada del destino.
    - *Verification Test:* `raw_acquisition_verifies_the_destination_independently`.
  - [x] **AC-05:** E01 usa `ewfacquire` y `ewfverify`; si faltan, falla explícitamente.
    - *Verification Test:* revisión de `acquisition/ewf.rs`; CI `forensic-tool-validation`.
  - [x] **AC-06:** AFF4 usa `aff4imager`; sin verificador disponible el resultado es `UNVERIFIED`.
    - *Verification Test:* revisión de `acquisition/aff4.rs`; manifiesto `classify`.
  - [x] **AC-07:** Se rechaza el disco del sistema y se evita sobrescribir el destino.
    - *Verification Test:* `raw_acquisition_refuses_to_overwrite_an_existing_artifact`; `platform::check_system_disk`.

### Feature 3: Cadena de custodia
- **REQ-03:** Cadena encadenada por evidencia y auditoría separada por caso.
  - [x] **AC-08:** Crear/actualizar un caso no viola claves foráneas.
    - *Verification Test:* `case_audit_events_use_the_case_foreign_key`.
  - [x] **AC-09:** Modificar o eliminar eventos de custodia es bloqueado por triggers.
    - *Verification Test:* `evidence_custody_chain_is_verifiable_and_append_only`.
  - [x] **AC-10:** La verificación detecta contenido alterado, huecos de secuencia y reordenación.
    - *Verification Test:* `core/src/custody.rs` (5 tests).

### Feature 4: Autenticación y autorización
- **REQ-04:** Sin credenciales por defecto; bloqueo de fuerza bruta; RBAC y pertenencia.
  - [x] **AC-11:** El usuario `admin-001` sembrado queda desactivado tras la migración.
    - *Verification Test:* `migrations_enable_foreign_keys_and_disable_default_admin`.
  - [x] **AC-12:** Los intentos fallidos se registran con `await` y bajo mutex; 5 fallos bloquean 15 minutos.
    - *Verification Test:* revisión de `commands/auth.rs`; prueba de integración de migraciones.
  - [x] **AC-13:** Un usuario no miembro recibe denegación al acceder a un caso ajeno.
    - *Verification Test:* `core/src/rbac.rs::non_admin_needs_case_membership`.

### Feature 5: Informes
- **REQ-05:** Informe y manifiesto separado; sin hash "PENDING".
  - [x] **AC-14:** El HTML/PDF no incluye un hash propio; se genera un manifiesto con hashes finales.
    - *Verification Test:* revisión de `commands/reports.rs` y plantillas; comando `verify_report_integrity`.

### Feature 6: Frontend
- **REQ-06:** Sin datos simulados.
  - [x] **AC-15:** Fuera de Tauri toda llamada falla con mensaje explícito; no hay `mockData`.
    - *Verification Test:* `src/lib/api.ts`; `npm run lint && npm test && npm run build`.

### Feature 7: Pendiente (no verificado)
- [ ] **AC-16:** Cifrado de SQLite en reposo con clave gestionada por el SO.
- [ ] **AC-17:** Firma de eventos de custodia individuales (hoy se firman manifiestos).
- [ ] **AC-18:** Validación con datasets forenses sintéticos por módulo y plataforma.
- [ ] **AC-19:** Asistente de inteligencia local con referencias obligatorias.

---

## 4. UI/UX & AESTHETIC CONTRACT (`@ui-artisan` Gate)

- **Visual Direction:** Precisión técnica sobria, alta densidad, superficies en capas.
- **Design Tokens:** definidos en `src/index.css` y `tailwind.config.js`.
- **Mandatory UI States:** skeletons, empty states y errores recuperables en vistas con datos.
- **Responsiveness:** 375/768/1440; sin scroll horizontal.
- **Accessibility:** foco visible, etiquetas asociadas, contraste AA.
- **Prohibido:** porcentajes simulados, hashes inventados, resultados ficticios.

---

## 5. EDGE CASES & ERROR HANDLING MATRIX

| Scenario | Trigger | Expected System Behavior | Status |
| :--- | :--- | :--- | :--- |
| Evidencia corrupta | Hash recalculado distinto | `FAILED`, evento de custodia, sin conclusión | Implementado |
| Herramienta ausente | `ewfacquire`/`aff4imager` no instalada | Error explícito; nunca fallback silencioso | Implementado |
| Disco lleno | Espacio insuficiente | Rechazo previo con tamaño requerido | Implementado |
| Ruta maliciosa | `..`, symlink en destino, fuera de roots | Rechazo con error de política | Implementado |
| Cancelación | Operador cancela adquisición | Se elimina el artefacto parcial y se marca fallo | Implementado para RAW |
| Reinicio durante operación | Proceso muerto | La UI no debe afirmar éxito; estado `running` requiere revisión | Pendiente de recuperación automática |
| Cadena alterada | UPDATE/DELETE directo | Trigger aborta; verificación detecta reescritura | Implementado |
| Sesión expirada | Token caducado | `401` lógico y redirección a login | Implementado |
| Acceso cruzado | Usuario ajeno al caso | Denegación sin filtrar datos | Implementado |

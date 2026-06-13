# ForensatorAAP — Flujos de Usuario y Navegación

> Diagramas de flujo, mapas de navegación, estados y atajos de teclado
> Versión 0.1.0 | Última actualización: 2026-06-12

---

## 1. Diagramas de Flujo

### 1.1 Flujo 1: Nuevo Caso Forense (flujo completo)

```
┌─────────────────────────────────────────────────────────────────────┐
│                    FLUJO: NUEVO CASO FORENSE                        │
└─────────────────────────────────────────────────────────────────────┘

    ┌──────────┐
    │  INICIO  │
    └────┬─────┘
         │
         ▼
    ┌──────────────────┐     ┌──────────────────────┐
    │  Usuario hace     │────▶│  Dashboard           │
    │  click en         │     │  [+ Nuevo Caso]      │
    │  "+ Nuevo Caso"   │     └──────────────────────┘
    └──────────────────┘
         │
         ▼
    ┌──────────────────┐
    │  MODAL: Formulario│
    │  de Nuevo Caso    │
    │                   │
    │  • Número (auto)  │
    │  • Título *       │
    │  • Prioridad *    │
    │  • Descripción    │
    │  • Examinador     │
    │  • Juzgado        │
    └────────┬─────────┘
             │
        ┌────┴────┐
        │ Validar │
        └────┬────┘
         ╱       ╲
       ╱           ╲
     ╱ Errado       ╲ Válido
    ╱                 ╲
    ▼                   ▼
┌──────────┐     ┌──────────────────┐
│ Mostrar  │     │ Caso creado      │
│ errores  │     │ ID generado      │
│ inline   │     └────────┬─────────┘
└──────────┘              │
     ▲                    ▼
     │              ┌──────────────────┐
     └──────────────│  ¿Agregar        │
                    │  evidencia ahora? │
                    └───────┬──────────┘
                      ╱           ╲
                    ╱               ╲
                  ╱                   ╲
                ╱                       ╲
              ▼                           ▼
        ┌───────────┐             ┌──────────────────┐
        │  SÍ       │             │  NO               │
        │           │             │  Ir a detalle     │
        │           │             │  de caso vacío    │
        │           │             └──────────────────┘
        │           │                      │
        ▼           │                      ▼
┌─────────────────┐ │              ┌──────────────────┐
│ WIZARD: Adquirir│ │              │  Usuario agrega  │
│ Evidencia       │ │              │  evidencia luego │
│                 │ │              │  desde tab       │
│ Paso 1: Tipo    │ │              │  "Evidencias"    │
│ Paso 2: Fuente  │ │              └──────────────────┘
│ Paso 3: Config  │ │
│ Paso 4: Adquirir│ │
└────────┬────────┘ │
         │          │
         ▼          │
┌─────────────────┐ │
│ Sistema:        │ │
│ • Lee fuente    │ │
│ • Genera imagen │ │
│ • Calcula hash  │ │
│   SHA-256 + MD5 │ │
│ • Registra en   │ │
│   cadena custody│ │
└────────┬────────┘ │
         │          │
         ▼          │
┌─────────────────┐ │
│ ¿Verificación   │ │
│ post-adquisición│ │
│ (re-hash)?      │ │
└──────┬──────────┘ │
   ╱         ╲      │
 ╱             ╲    │
▼               ▼   │
┌──────┐  ┌──────┐  │
│ ✅ OK│  │ ❌   │  │
│      │  │ FAIL │  │
└──┬───┘  └──┬───┘  │
   │         │      │
   │         ▼      │
   │   ┌──────────┐ │
   │   │ ALERTA:  │ │
   │   │ Hash no  │ │
   │   │ coincide │ │
   │   │ [Reintent.│ │
   │   │  Cancelar]│ │
   │   └──────────┘ │
   │         │      │
   ▼         ▼      │
┌─────────────────────────────────────────────┐
│  Evidencia registrada en el caso            │
│  Estado: Lista para análisis                │
└────────────────────┬────────────────────────┘
                     │
                     ▼
              ┌──────────────────┐
              │  Seleccionar     │
              │  módulos de      │
              │  análisis        │
              │                  │
              │  ☑ Disk Imaging  │
              │  ☑ Memory        │
              │  ☐ Mobile        │
              │  ☐ Network       │
              │  ☐ Log Analysis  │
              │  ☐ Firmware      │
              └────────┬─────────┘
                       │
                       ▼
              ┌──────────────────┐
              │  ¿Ejecutar en    │
              │  paralelo o      │
              │  secuencial?     │
              └────────┬─────────┘
                 ╱           ╲
               ╱               ╲
             ▼                   ▼
       ┌───────────┐     ┌──────────────┐
       │ PARALELO  │     │ SECUENCIAL   │
       │           │     │              │
       │ Module A ▶│     │ Module A ▶   │
       │ Module B ▶│     │ (espera A)   │
       │ Module C ▶│     │ Module B ▶   │
       └─────┬─────┘     │ Module C ▶   │
             │           └──────┬───────┘
             │                  │
             └────────┬─────────┘
                      │
                      ▼
              ┌──────────────────┐
              │  Sistema ejecuta │
              │  análisis        │
              │                  │
              │  Para cada       │
              │  módulo:         │
              │  • Configurar    │
              │  • Ejecutar      │
              │  • Monitorear    │
              │  • Almacenar     │
              │    resultados    │
              └────────┬─────────┘
                       │
                       ▼
              ┌──────────────────┐
              │  ¿Todos          │
              │  completados?    │
              └────────┬─────────┘
                 ╱           ╲
               ╱               ╲
             ▼                   ▼
       ┌───────────┐     ┌──────────────┐
       │ SÍ        │     │ PARCIAL      │
       │           │     │              │
       │ Todos ✅  │     │ Algunos ✅   │
       │           │     │ Algunos 🔶   │
       │           │     │ Algunos ❌   │
       └─────┬─────┘     └──────┬───────┘
             │                  │
             │                  ▼
             │           ┌──────────────┐
             │           │ Revisar      │
             │           │ hallazgos    │
             │           │ disponibles  │
             │           │              │
             │           │ • Reintentar │
             │           │   fallidos   │
             │           │ • Continuar  │
             │           │   con lo     │
             │           │   disponible │
             │           └──────┬───────┘
             │                  │
             └────────┬─────────┘
                      │
                      ▼
              ┌──────────────────┐
              │  Revisión de     │
              │  Hallazgos       │
              │                  │
              │  • Ver tabla de  │
              │    resultados    │
              │  • Filtrar       │
              │  • Marcar como   │
              │    relevante     │
              │  • Agregar al    │
              │    informe       │
              └────────┬─────────┘
                       │
                       ▼
              ┌──────────────────┐
              │  Generar         │
              │  Informe         │
              │                  │
              │  • Seleccionar   │
              │    secciones     │
              │  • Editar        │
              │    narrativa     │
              │  • Vista previa  │
              │  • Exportar      │
              │    PDF / HTML    │
              └────────┬─────────┘
                       │
                       ▼
              ┌──────────────────┐
              │  ¿Cerrar caso?   │
              └────────┬─────────┘
                 ╱           ╲
               ╱               ╲
             ▼                   ▼
       ┌───────────┐     ┌──────────────┐
       │ SÍ        │     │ NO           │
       │           │     │              │
       │ Estado:   │     │ Estado:      │
       │ Cerrado   │     │ Archivado    │
       │           │     │ (abierto para│
       │ Bloqueado │     │  consultas)  │
       │ para      │     │              │
       │ edición   │     └──────────────┘       ─ ─ ─ ┐
       └───────────┘                                   │
                                                       │
              ┌──────────────────┐                     │
              │  FIN             │◀────────────────────┘
              └──────────────────┘
```

### 1.2 Flujo 2: Análisis Rápido

```
┌─────────────────────────────────────────────────────────────────────┐
│                    FLUJO: ANÁLISIS RÁPIDO                           │
└─────────────────────────────────────────────────────────────────────┘

    ┌──────────┐
    │  INICIO  │
    └────┬─────┘
         │
         ▼
    ┌──────────────────┐
    │  Usuario conecta │
    │  dispositivo     │
    │  (USB, móvil,    │
    │   red, etc.)     │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  SISTEMA:        │
    │  Detección       │
    │  automática de   │
    │  dispositivo     │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐     ┌──────────────────────┐
    │  ¿Dispositivo    │────▶│  NO detectado         │
    │  reconocido?     │ NO  │                       │
    └────────┬─────────┘     │  Toast: "Dispositivo │
         SÍ │                │  no reconocido"       │
             │               │  [Ayuda] [Cancelar]   │
             ▼               └──────────────────────┘
    ┌──────────────────┐
    │  NOTIFICACIÓN:   │
    │  "Dispositivo    │
    │   detectado:     │
    │   [tipo] [nombre]│
    │   [Abrir] [Ignor]│
    └────────┬─────────┘
             │
        [Abrir]
             │
             ▼
    ┌──────────────────┐
    │  PANEL: Análisis │
    │  Rápido          │
    │                  │
    │  Dispositivo:    │
    │  USB 3.0 - 64GB  │
    │                  │
    │  Análisis rápido:│
    │  ☑ Archivos      │
    │    recientes     │
    │  ☑ USB history   │
    │  ☑ Auto-runs     │
    │  ☐ Full scan     │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  [Iniciar        │
    │   Análisis       │
    │   Rápido ▶]      │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  SISTEMA:        │
    │  • Montar imagen │
    │  • Extraer datos │
    │    clave         │
    │  • Generar       │
    │    resumen       │
    │                  │
    │  ████████░░ 80%  │
    │  ETA: 45 seg     │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  VISTA RESUMEN:  │
    │                  │
    │  📊 Resumen      │
    │  ┌────────────┐  │
    │  │Archivos: 142│  │
    │  │Recientes: 23│  │
    │  │Alertas: 3   │  │
    │  │Suspiciosos:1│  │
    │  └────────────┘  │
    │                  │
    │  📋 Hallazgos    │
    │  ┌────────────┐  │
    │  │⚠️ Archivo   │  │
    │  │  sospechoso │  │
    │  │  en /temp/  │  │
    │  │             │  │
    │  │ℹ️ 15 archivos│  │
    │  │  modificados│  │
    │  │  últimos 7d │  │
    │  └────────────┘  │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  ¿Acción         │
    │  siguiente?      │
    └────────┬─────────┘
       ╱     │     ╲
     ╱       │       ╲
    ▼        ▼        ▼
┌────────┐┌────────┐┌────────────┐
│Exportar││Crear   ││Descartar   │
│hallazgos││caso    ││resultado   │
│        ││formal  ││            │
│[CSV]   ││con estos││[Eliminar]  │
│[PDF]   ││datos   ││            │
│[JSON]  ││        ││            │
└────────┘└────────┘└────────────┘
              │
              ▼
        (Continúa en
         Flujo 1 desde
         "Caso creado")

    ┌──────────┐
    │  FIN     │
    └──────────┘
```

### 1.3 Flujo 3: Revisión de Caso Existente

```
┌─────────────────────────────────────────────────────────────────────┐
│                    FLUJO: REVISIÓN DE CASO                          │
└─────────────────────────────────────────────────────────────────────┘

    ┌──────────┐
    │  INICIO  │
    └────┬─────┘
         │
         ▼
    ┌──────────────────┐
    │  Usuario abre    │
    │  lista de casos  │
    │  (sidebar / nav) │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  LISTA DE CASOS  │
    │                  │
    │  🔍 Filtrar:     │
    │  • Estado        │
    │  • Prioridad     │
    │  • Fecha         │
    │  • Examinador    │
    │  • Texto libre   │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  Selecciona caso │
    │  (click en row   │
    │   o Ctrl+Enter)  │
    └────────┬─────────┘
             │
             ▼
    ┌──────────────────┐
    │  DETALLE DE CASO │
    │                  │
    │  Header:         │
    │  FC-2026-0142    │
    │  Título + Badge  │
    │  prioridad       │
    │                  │
    │  Tabs:           │
    │  [General]       │
    │  [Evidencias]    │
    │  [Análisis]      │
    │  [Informes]      │
    │  [Custodia]      │
    └────────┬─────────┘
             │
     ┌───────┼───────┬───────────┐
     │       │       │           │
     ▼       ▼       ▼           ▼
┌────────┐┌──────┐┌───────┐┌──────────┐
│Tab:    ││Tab:  ││Tab:   ││Tab:      │
│General ││Evid. ││Anális.││Informes  │
│        ││      ││       ││          │
│• Info  ││• Lista││• Lista││• Lista  │
│• Timeline││• Det.││• Resul││• Preview│
│• Notas ││• Adq.││• Hall.││• Editor │
│        ││  nueva││• Exp. ││• Export │
└───┬────┘└──┬───┘└───┬───┘└────┬─────┘
    │        │        │         │
    └────────┴────┬───┴─────────┘
                  │
                  ▼
         ┌────────────────┐
         │  ¿Qué necesita │
         │  hacer el      │
         │  usuario?      │
         └────────┬───────┘
            ╱     │      ╲
          ╱       │        ╲
        ╱         │          ╲
      ▼           ▼            ▼
┌──────────┐┌──────────┐┌──────────────┐
│Revisar   ││Agregar   ││Actualizar    │
│evidencias││notas     ││informe       │
│y análisis││          ││              │
│          ││          ││              │
│• Ver     ││• Escribir││• Seleccionar │
│  hallaz- ││  nota    ││  secciones   │
│  gos     ││  con     ││• Editar      │
│• Ejecutar││  timestamp││  narrativa   │
│  nuevo   ││  automático││• Vista previa│
│  análisis││• Adjuntar││• Exportar    │
│• Exportar││  archivos││  PDF/HTML    │
│  datos   ││          ││              │
└────┬─────┘└────┬─────┘└──────┬───────┘
     │           │             │
     └───────────┼─────────────┘
                 │
                 ▼
         ┌────────────────┐
         │  ¿Cerrar       │
         │  sesión de     │
         │  trabajo?      │
         └────────┬───────┘
            ╱           ╲
          ╱               ╲
        ▼                   ▼
  ┌───────────┐     ┌──────────────┐
  │ SÍ        │     │ NO           │
  │           │     │              │
  │ Guardar   │     │ Mantener     │
  │ auto de   │     │ caso abierto │
  │ cambios   │     │ en background│
  │           │     │              │
  │ Registrar │     │ (usuario     │
  │ en cadena │     │  puede       │
  │ custodia  │     │  volver)     │
  └─────┬─────┘     └──────────────┘
        │
        ▼
  ┌──────────┐
  │  FIN     │
  └──────────┘
```

### 1.4 Flujo 4: Adquisición de Evidencia (Wizard Detallado)

```
┌─────────────────────────────────────────────────────────────────────┐
│                WIZARD: ADQUISICIÓN DE EVIDENCIA                     │
└─────────────────────────────────────────────────────────────────────┘

PASO 1: TIPO DE EVIDENCIA
━━━━━━━━━━━━━━━━━━━━━━━━━

┌─────────────────────────────────────────────────────────────┐
│  Paso 1 de 4 — Tipo de Evidencia                            │
│                                                             │
│  Seleccione el tipo de evidencia a adquirir:                │
│                                                             │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐                  │
│  │ 💾       │  │ 📱       │  │ 🌐       │                  │
│  │ Disco    │  │ Disposit.│  │ Red /    │                  │
│  │ Físico   │  │ Móvil    │  │ PCAP     │                  │
│  └──────────┘  └──────────┘  └──────────┘                  │
│                                                             │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐                  │
│  │ 🧠       │  │ 📜       │  │ 🔧       │                  │
│  │ Memoria  │  │ Logs     │  │ Firmware │                  │
│  │ RAM      │  │          │  │          │                  │
│  └──────────┘  └──────────┘  └──────────┘                  │
│                                                             │
│                              [Cancelar]  [Siguiente →]      │
└─────────────────────────────────────────────────────────────┘
         │
         ▼
PASO 2: FUENTE / CONFIGURACIÓN
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

  Si "Disco Físico":
  ┌─────────────────────────────────────────────────────────────┐
  │  Paso 2 de 4 — Configuración de Adquisición                │
  │                                                             │
  │  Disco origen:                                              │
  │  ┌─────────────────────────────────────────────────────┐    │
  │  │ [Detectar discos]                              🔄  │    │
  │  │                                                     │    │
  │  │  • /dev/sda — Samsung SSD 860 EVO 500GB            │    │
  │  │  • /dev/sdb — WD Blue 1TB                          │    │
  │  │  • /dev/sdc — Kingston DataTraveler 64GB (USB)  ● │    │
  │  └─────────────────────────────────────────────────────┘    │
  │                                                             │
  │  Formato de imagen:                                         │
  │  ┌─────────────────────────────────────────────────────┐    │
  │  │ ● Raw (dd)        — Sin compresión, máximo compat.  │    │
  │  │ ○ E01 (EnCase)    — Con compresión, metadatos       │    │
  │  │ ○ AFF4            — Formato avanzado, multi-segmento│    │
  │  └─────────────────────────────────────────────────────┘    │
  │                                                             │
  │  Opciones:                                                  │
  │  ☑ Verificar hash post-adquisición                         │
  │  ☑ Calcular SHA-256 (recomendado)                          │
  │  ☑ Calcular MD5 (compatibilidad)                           │
  │  ☐ Segmentar imagen (tamaño por archivo: [2048] MB)        │
  │                                                             │
  │  Ruta de destino:                                           │
  │  ┌──────────────────────────────────────┐ ┌──────────┐     │
  │  │ C:\ForensatorAAP\casos\FC-0142\     │ │ [Browse] │     │
  │  └──────────────────────────────────────┘ └──────────┘     │
  │                                                             │
  │  Espacio disponible: 234 GB  |  Tamaño estimado: 468 GB    │
  │  ⚠️ Espacio insuficiente. Se necesita al menos 500 GB.     │
  │                                                             │
  │                        [← Anterior]  [Siguiente →]          │
  └─────────────────────────────────────────────────────────────┘

  Si "Dispositivo Móvil":
  ┌─────────────────────────────────────────────────────────────┐
  │  Paso 2 de 4 — Dispositivo Móvil                           │
  │                                                             │
  │  Dispositivos detectados:                                   │
  │  ┌─────────────────────────────────────────────────────┐    │
  │  │  📱 iPhone 14 Pro — Serial: XXXX  [Conectar]       │    │
  │  │  📱 Samsung S23 — Serial: YYYY  [Conectar]         │    │
  │  │  ⚠️ No se detectan más dispositivos                 │    │
  │  └─────────────────────────────────────────────────────┘    │
  │                                                             │
  │  Datos a extraer:                                           │
  │  ☑ SMS / Mensajes                                          │
  │  ☑ Registro de llamadas                                    │
  │  ☑ Contactos                                               │
  │  ☑ Fotos y videos                                          │
  │  ☐ Datos de aplicaciones                                   │
  │  ☐ Ubicación GPS                                           │
  │  ☐ Wi-Fi networks                                          │
  │                                                             │
  │                        [← Anterior]  [Siguiente →]          │
  └─────────────────────────────────────────────────────────────┘
         │
         ▼
PASO 3: CONFIRMAR
━━━━━━━━━━━━━━━━━

  ┌─────────────────────────────────────────────────────────────┐
  │  Paso 3 de 4 — Confirmación                                 │
  │                                                             │
  │  Resumen de la adquisición:                                 │
  │                                                             │
  │  ┌─────────────────────────────────────────────────────┐    │
  │  │  Tipo:           Disco físico                       │    │
  │  │  Origen:         /dev/sdc (Kingston 64GB USB)       │    │
  │  │  Formato:        Raw (dd)                           │    │
  │  │  Destino:        C:\...\FC-0142\evidence\           │    │
  │  │  Verificación:   SHA-256 + MD5 post-adquisición     │    │
  │  │  Tamaño est.:    ~58 GB                             │    │
  │  │  Tiempo est.:    ~12 minutos                        │    │
  │  └─────────────────────────────────────────────────────┘    │
  │                                                             │
  │  ⚠️ Esta operación creará una copia bit-a-bit del          │
  │  dispositivo original. El proceso es solo lectura y        │
  │  no modifica la evidencia fuente.                          │
  │                                                             │
  │  ☑ Confirmo que deseo proceder con la adquisición          │
  │                                                             │
  │                [← Anterior]  [Iniciar Adquisición ▶]       │
  └─────────────────────────────────────────────────────────────┘
         │
         ▼
PASO 4: ADQUISICIÓN EN CURSO
━━━━━━━━━━━━━━━━━━━━━━━━━━━━

  ┌─────────────────────────────────────────────────────────────┐
  │  Paso 4 de 4 — Adquisición en progreso                      │
  │                                                             │
  │  ████████████████████████░░░░░░░░  78%                      │
  │  45.2 GB / 58.0 GB — ETA: 3 min 12 seg                     │
  │                                                             │
  │  ┌─ Log ──────────────────────────────────────────────┐     │
  │  │ [14:00:01] Iniciando adquisición dd...              │     │
  │  │ [14:00:01] Origen: /dev/sdc → Destino: evidence.raw│     │
  │  │ [14:00:02] Block size: 4096, sync                   │     │
  │  │ [14:02:15] Progreso: 25% (14.5 GB)                  │     │
  │  │ [14:04:30] Progreso: 50% (29.0 GB)                  │     │
  │  │ [14:06:45] Progreso: 75% (43.5 GB)                  │     │
  │  │ [14:07:58] Progreso: 78% (45.2 GB)                  │     │
  │  │ [14:08:00] █                                        │     │
  │  └─────────────────────────────────────────────────────┘     │
  │                                                             │
  │  [Pausar ⏸]  [Cancelar ■]                                   │
  │                                                             │
  │  ⚠️ No desconecte el dispositivo durante la adquisición     │
  └─────────────────────────────────────────────────────────────┘
         │
         ▼ (completado)
  ┌─────────────────────────────────────────────────────────────┐
  │  Paso 4 de 4 — Adquisición completada ✅                    │
  │                                                             │
  │  ✅ Adquisición completada exitosamente                     │
  │                                                             │
  │  ┌─────────────────────────────────────────────────────┐    │
  │  │  Archivo:       evidence.raw                        │    │
  │  │  Tamaño:        58.0 GB                             │    │
  │  │  Duración:      8 min 42 seg                        │    │
  │  │  Velocidad:     111 MB/s promedio                   │    │
  │  │                                                     │    │
  │  │  SHA-256:  a1b2c3d4e5f6... [📋]                    │    │
  │  │  MD5:      7f8a9b0c1d2e... [📋]                    │    │
  │  │                                                     │    │
  │  │  Verificación: ✅ Hash coincide — Integridad OK     │    │
  │  └─────────────────────────────────────────────────────┘    │
  │                                                             │
  │  Registrado en cadena de custodia:                          │
  │  ● 2026-06-12 14:00:01 — Adquisición — María García #4521  │
  │                                                             │
  │           [← Volver al caso]  [Iniciar análisis →]          │
  └─────────────────────────────────────────────────────────────┘
```

---

## 2. Mapa de Navegación Completo

```
┌─────────────────────────────────────────────────────────────────────────┐
│                        MAPA DE NAVEGACIÓN                               │
│                        ForensatorAAP v0.1.0                             │
└─────────────────────────────────────────────────────────────────────────┘

┌──────────┐
│   APP    │
│  SHELL   │
│          │
│ Sidebar  │─────── Ctrl+K (Search Global)
│ Topbar   │─────── Ctrl+, (Configuración)
│          │
└────┬─────┘
     │
     ├── 📊 DASHBOARD ──────────────────────────────────────────────┐
     │   │                                                           │
     │   ├── Stat Cards (4) ──── click ──▶ Filtrar lista casos      │
     │   │                                                           │
     │   ├── Gráfico Actividad ── click barra ──▶ Casos de ese día  │
     │   │                                                           │
     │   ├── Casos Recientes ── click row ──▶ Detalle de caso       │
     │   │                                                           │
     │   └── Accesos Rápidos ── click ──▶ Módulo forense (nuevo)    │
     │                                                               │
     ├── 📁 CASOS ──────────────────────────────────────────────────┐
     │   │                                                           │
     │   ├── Lista de Casos                                         │
     │   │   ├── Filtros (estado, prioridad, fecha, examinador)     │
     │   │   ├── Búsqueda (texto libre)                             │
     │   │   ├── Ordenamiento (columnas)                            │
     │   │   ├── Selección múltiple ──▶ Acciones en lote            │
     │   │   └── Click row ──▶ Detalle de Caso                      │
     │   │                                                           │
     │   ├── [+ Nuevo Caso] ──▶ Modal Formulario                    │
     │   │                                                           │
     │   └── Detalle de Caso                                        │
     │       │                                                       │
     │       ├── Tab: General                                        │
     │       │   ├── Info del caso                                   │
     │       │   ├── Timeline de eventos                             │
     │       │   └── Notas del examinador                            │
     │       │                                                       │
     │       ├── Tab: Evidencias                                     │
     │       │   ├── Lista de evidencias                             │
     │       │   ├── [+ Adquirir] ──▶ Wizard Adquisición             │
     │       │   └── Click evi. ──▶ Detalle Evidencia                │
     │       │       ├── Metadatos                                   │
     │       │       ├── Cadena de custodia                          │
     │       │       └── Análisis realizados                         │
     │       │                                                       │
     │       ├── Tab: Análisis                                       │
     │       │   ├── Lista de análisis por evidencia                 │
     │       │   ├── [+ Nuevo análisis] ──▶ Selector de módulo       │
     │       │   └── Click análisis ──▶ Vista de Módulo              │
     │       │       ├── Configuración                               │
     │       │       ├── Progreso                                    │
     │       │       ├── Resultados                                  │
     │       │       └── Hallazgos                                   │
     │       │                                                       │
     │       ├── Tab: Informes                                       │
     │       │   ├── Lista de informes                               │
     │       │   ├── [+ Nuevo informe] ──▶ Constructor               │
     │       │   └── Click informe ──▶ Editor de Informe             │
     │       │       ├── Selector de secciones                       │
     │       │       ├── Vista previa                                │
     │       │       ├── Editor de narrativa                         │
     │       │       └── Exportar (PDF / HTML)                       │
     │       │                                                       │
     │       └── Tab: Cadena de Custodia                             │
     │           ├── Timeline vertical                               │
     │           ├── Filtro por evidencia                            │
     │           └── [Exportar PDF]                                  │
     │                                                               │
     ├── 🛡 EVIDENCIAS (vista global) ──────────────────────────────┐
     │   ├── Lista global de evidencias (todos los casos)           │
     │   ├── Filtros: caso, tipo, fecha, estado                     │
     │   └── Click ──▶ Detalle de Evidencia (mismo que en caso)     │
     │                                                               │
     ├── MÓDULOS FORENSES (acceso directo) ────────────────────────┐
     │   │                                                          │
     │   ├── 💾 Disk Imaging                                        │
     │   │   ├── Configurar adquisición                             │
     │   │   ├── Progreso en tiempo real                            │
     │   │   └── Resultados (imagen creada)                         │
     │   │                                                          │
     │   ├── 🧠 Memory Forensics                                    │
     │   │   ├── Selector de dump + plugins                         │
     │   │   ├── Progreso + log                                     │
     │   │   └── Resultados (procesos, redes, DLLs, etc.)           │
     │   │                                                          │
     │   ├── 📱 Mobile Forensics                                    │
     │   │   ├── Detector de dispositivos                           │
     │   │   ├── Selector de datos                                  │
     │   │   └── Resultados (SMS, llamadas, fotos, apps)            │
     │   │                                                          │
     │   ├── 🌐 Network Forensics                                   │
     │   │   ├── Selector de PCAP + filtros                         │
     │   │   ├── Visualización de conexiones                        │
     │   │   └── Resultados (tráfico, alertas)                      │
     │   │                                                          │
     │   ├── 📜 Log Analysis                                        │
     │   │   ├── Selector de logs + filtros                         │
     │   │   ├── Correlación de eventos                             │
     │   │   └── Resultados (timeline, patrones)                    │
     │   │                                                          │
     │   └── 🔧 Firmware Analysis                                   │
     │       ├── Upload de firmware                                 │
     │       ├── Filesystem viewer                                  │
     │       └── Resultados (strings, binarios)                     │
     │                                                               │
     ├── 📄 INFORMES (vista global) ───────────────────────────────┐
     │   ├── Lista de todos los informes                            │
     │   ├── Filtros: caso, fecha, estado                           │
     │   └── Click ──▶ Editor de Informe                            │
     │                                                               │
     └── ⚙️ CONFIGURACIÓN ─────────────────────────────────────────┐
         ├── Perfil de usuario                                      │
         ├── Preferencias de la aplicación                          │
         ├── Rutas de herramientas externas                         │
         └── Almacenamiento                                         │
```

### 2.1 Jerarquía de Rutas

```
/                           → Dashboard
/cases                      → Lista de casos
/cases/new                  → Modal nuevo caso (overlay)
/cases/:caseId              → Detalle de caso (tab: General)
/cases/:caseId/evidence     → Tab Evidencias
/cases/:caseId/evidence/new → Wizard adquisición (overlay)
/cases/:caseId/evidence/:evId → Detalle evidencia (modal/page)
/cases/:caseId/analysis     → Tab Análisis
/cases/:caseId/analysis/:anId → Vista de módulo (overlay/page)
/cases/:caseId/reports      → Tab Informes
/cases/:caseId/reports/:rpId → Editor de informe
/cases/:caseId/custody      → Tab Cadena de Custodia
/evidence                   → Vista global de evidencias
/evidence/:evId             → Detalle de evidencia global
/modules/disk               → Disk Imaging (standalone)
/modules/memory             → Memory Forensics (standalone)
/modules/mobile             → Mobile Forensics (standalone)
/modules/network            → Network Forensics (standalone)
/modules/logs               → Log Analysis (standalone)
/modules/firmware           → Firmware Analysis (standalone)
/reports                    → Vista global de informes
/reports/:rpId              → Editor de informe global
/settings                   → Configuración
/settings/profile           → Tab Perfil
/settings/app               → Tab Aplicación
/settings/tools             → Tab Herramientas
/settings/storage           → Tab Almacenamiento
```

---

## 3. Estados de Componentes

### 3.1 Matriz de Estados por Componente

```
COMPONENTE          │ LOADING         │ EMPTY              │ ERROR              │ SUCCESS
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Dashboard Stats     │ Skeleton cards  │ "0" con muted text │ "—" + tooltip      │ Valor + delta
                    │ (shimmer)       │                    │ error              │
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Lista de Casos      │ Skeleton rows   │ Ilustración +      │ Toast error +      │ Filas
                    │ (6 filas)       │ "No hay casos" +   │ botón reintentar   │ renderizadas
                    │                 │ [Crear caso]       │                    │
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Detalle de Caso     │ Skeleton        │ (No aplica,        │ Alert banner +     │ Contenido
                    │ completo        │  siempre hay       │ botón recargar     │ cargado
                    │                 │  metadata)         │                    │
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Lista Evidencias    │ Skeleton rows   │ Ilustración +      │ Toast error +      │ Filas con
                    │                 │ "Sin evidencias" + │ retry              │ evidencias
                    │                 │ [Adquirir]         │                    │
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Hash Display        │ Skeleton inline │ (No aplica)        │ "Error calculando" │ Hash + [📋]
                    │                 │                    │ + reintentar       │
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Análisis Progreso   │ (Es el estado   │ (No aplica)        │ Banner rojo +      │ Barra 100%
                    │  principal)     │                    │ log con error +    │ + check +
                    │                 │                    │ [Reintentar]       │ resultados
                    │                 │                    │ [Cancelar]         │ disponibles
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Resultados Tabla    │ Skeleton rows   │ "Sin hallazgos"    │ Toast error +      │ Tabla con
                    │                 │ (puede ser normal) │ retry              │ hallazgos
                    │                 │                    │                    │ + filtros
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Informe Preview     │ Skeleton        │ "Sin contenido" +  │ "Error generando" │ Vista previa
                    │                 │ [Agregar secciones]│ + retry            │ renderizada
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Cadena de Custodia  │ Skeleton        │ "Sin registros"    │ "Error cargando"   │ Timeline
                    │ timeline        │ (no aplica en      │ + retry            │ completa
                    │                 │  caso normal)      │                    │
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Config Tools        │ Verificando...  │ "Sin herramientas  │ Badge ❌ + mensaje │ Badge ✅
                    │ (spin en test)  │  configuradas"     │ + ruta incorrecta  │ + versión
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Wizard Adquisición  │ Detectando      │ "No se detectan    │ Alerta específica  │ Paso
                    │ dispositivos    │  dispositivos" +   │ por paso +         │ completado
                    │                 │  [Ayuda]           │ opciones           │ ✅
────────────────────┼─────────────────┼────────────────────┼────────────────────┼────────────
Export (PDF/HTML)   │ Spinner +       │ (No aplica)        │ Toast error +      │ Toast éxito
                    │ "Generando..."  │                    │ [Reintentar]       │ + descarga
                    │ barra indeterm. │                    │                    │ automática
────────────────────┴─────────────────┴────────────────────┴────────────────────┴────────────
```

### 3.2 Estados de la Tabla de Análisis

```
┌─────────────────────────────────────────────────────────────────────┐
│ ESTADOS DEL ANÁLISIS                                                │
└─────────────────────────────────────────────────────────────────────┘

IDLE (Sin iniciar):
┌──────────┬──────────┬────────┬────────┬─────────────┐
│ Módulo   │ Estado   │ Inicio │ Durac. │ Hallazgos   │
├──────────┼──────────┼────────┼────────┼─────────────┤
│ Memory   │ ⏳ Pend. │   —    │   —    │      —      │
└──────────┴──────────┴────────┴────────┴─────────────┘

RUNNING (En progreso):
┌──────────┬───────────────────┬────────┬────────┬─────────────┐
│ Módulo   │ Estado            │ Inicio │ Durac. │ Hallazgos   │
├──────────┼───────────────────┼────────┼────────┼─────────────┤
│ Memory   │ 🔶 67% ██████░░░ │ 14:00  │ 4:32   │ 12 prelim.  │
└──────────┴───────────────────┴────────┴────────┴─────────────┘

COMPLETED (Completado):
┌──────────┬──────────┬────────┬────────┬─────────────┐
│ Módulo   │ Estado   │ Inicio │ Durac. │ Hallazgos   │
├──────────┼──────────┼────────┼────────┼─────────────┤
│ Memory   │ ✅ Comp. │ 14:00  │ 6:45   │ 47          │
└──────────┴──────────┴────────┴────────┴─────────────┘

FAILED (Error):
┌──────────┬──────────────────┬────────┬────────┬─────────────┐
│ Módulo   │ Estado           │ Inicio │ Durac. │ Hallazgos   │
├──────────┼──────────────────┼────────┼────────┼─────────────┤
│ Memory   │ ❌ Error [Reint.]│ 14:00  │ 2:11   │ 0           │
└──────────┴──────────────────┴────────┴────────┴─────────────┘

PAUSED (Pausado):
┌──────────┬──────────────────┬────────┬────────┬─────────────┐
│ Módulo   │ Estado           │ Inicio │ Durac. │ Hallazgos   │
├──────────┼──────────────────┼────────┼────────┼─────────────┤
│ Memory   │ ⏸ Pausado [▶]   │ 14:00  │ 3:22   │ 8 prelim.   │
└──────────┴──────────────────┴────────┴────────┴─────────────┘

CANCELLED (Cancelado):
┌──────────┬──────────────────┬────────┬────────┬─────────────┐
│ Módulo   │ Estado           │ Inicio │ Durac. │ Hallazgos   │
├──────────┼──────────────────┼────────┼────────┼─────────────┤
│ Memory   │ ⬜ Cancelado     │ 14:00  │ 1:05   │ 3 prelim.   │
└──────────┴──────────────────┴────────┴────────┴─────────────┘
```

### 3.3 Estados de Integridad de Evidencia

```
VERIFIED (Integridad OK):
┌─────────────────────────────────────────────┐
│ Hash SHA-256: a1b2c3d4e5f6...         [📋]  │
│ Hash MD5:      7f8a9b0c1d2e...        [📋]  │
│                                             │
│ ✅ Integridad verificada                    │
│    Hash recalculado coincide con original   │
│    Última verificación: 12/06 14:30 UTC     │
└─────────────────────────────────────────────┘
  border-left: 3px solid #12b76a

UNVERIFIED (Sin verificar aún):
┌─────────────────────────────────────────────┐
│ Hash SHA-256: a1b2c3d4e5f6...         [📋]  │
│ Hash MD5:      7f8a9b0c1d2e...        [📋]  │
│                                             │
│ ⏳ Verificación pendiente                   │
│    [Verificar integridad ahora]             │
└─────────────────────────────────────────────┘
  border-left: 3px solid #f79009

COMPROMISED (Integridad fallida):
┌─────────────────────────────────────────────┐
│ Hash SHA-256: a1b2c3d4e5f6...         [📋]  │
│ Hash MD5:      7f8a9b0c1d2e...        [📋]  │
│                                             │
│ ❌ INTEGRIDAD COMPROMETIDA                  │
│    Hash recalculado NO coincide             │
│    Original:  a1b2c3d4e5f6...               │
│    Actual:    f6e5d4c3b2a1...               │
│    ⚠️ La evidencia puede haber sido         │
│    modificada. Notifique al supervisor.     │
└─────────────────────────────────────────────┘
  border-left: 3px solid #f04438
  bg: rgba(240,68,56,0.05)
```

### 3.4 Estados del Wizard de Adquisición

```
STEP 1 - Selección:
  Default:  Cards de tipo seleccionables
  Hover:    Card con border #06a7ef
  Selected: Card con bg accent-muted, border #06a7ef, check mark
  Error:    Ninguno (siempre hay tipos disponibles)

STEP 2 - Configuración:
  Default:  Form con valores por defecto
  Loading:  "Detectando dispositivos..." spinner
  Empty:    "No se detectan dispositivos" + [Re-detectar]
  Error:    "Error al detectar: [mensaje]" + [Reintentar]
  Warning:  "Espacio insuficiente" (si disco destino lleno)
  Disabled: "Siguiente" si no hay selección válida

STEP 3 - Confirmación:
  Default:  Resumen con checkbox de confirmación
  Disabled: "Iniciar" hasta marcar checkbox
  Warning:  Si hay warnings del paso 2, mostrarlos aquí también

STEP 4 - Ejecución:
  Running:  Barra progreso + log + [Pausar][Cancelar]
  Paused:   Barra estática + "En pausa" + [Reanudar][Cancelar]
  Completed:Check + hashes + [Volver][Analizar]
  Error:    Banner rojo + log con error highlight + [Reintentar][Cancelar]
  Cancelled: "Adquisición cancelada" + datos parciales + [Reintentar]
```

---

## 4. Atajos de Teclado

### 4.1 Globales (disponibles en toda la app)

| Atajo | Acción | Contexto |
|---|---|---|
| `Ctrl + K` | Búsqueda global (command palette) | Siempre |
| `Ctrl + ,` | Abrir configuración | Siempre |
| `Ctrl + Shift + D` | Ir al Dashboard | Siempre |
| `Ctrl + Shift + C` | Ir a lista de Casos | Siempre |
| `Ctrl + Shift + E` | Ir a Evidencias (global) | Siempre |
| `Ctrl + N` | Nuevo caso | Siempre |
| `Ctrl + Shift + N` | Nueva evidencia (si hay caso abierto) | En caso |
| `Ctrl + Q` | Cerrar aplicación (con confirmación) | Siempre |
| `F1` | Ayuda / Documentación | Siempre |
| `F11` | Pantalla completa | Siempre |
| `Escape` | Cerrar modal/dropdown/toast/panel | Siempre |
| `Alt + ←` | Navegar atrás (historial) | Siempre |
| `Alt + →` | Navegar adelante (historial) | Siempre |
| `?` | Mostrar lista de atajos (modal) | Fuera de inputs |

### 4.2 Navegación y Listas

| Atajo | Acción | Contexto |
|---|---|---|
| `↑` / `↓` | Navegar entre filas/items | Tablas, listas |
| `Enter` | Abrir item seleccionado | Tablas, listas |
| `Ctrl + Enter` | Abrir item en nueva vista/pestaña | Tablas |
| `Space` | Seleccionar/deseleccionar fila (checkbox) | Tablas con selección |
| `Ctrl + A` | Seleccionar todas las filas | Tablas con selección |
| `Delete` | Eliminar selección (con confirmación) | Tablas con selección |
| `Ctrl + F` | Enfocar búsqueda/filtro de la tabla | En vistas con tabla |
| `Page Up` / `Page Down` | Navegar páginas (paginación) | Tablas paginadas |

### 4.3 Casos

| Atajo | Acción | Contexto |
|---|---|---|
| `Ctrl + N` | Nuevo caso | Lista de casos |
| `Ctrl + E` | Editar caso | Detalle de caso |
| `Ctrl + Shift + A` | Agregar evidencia | Detalle de caso |
| `Ctrl + 1` | Tab: General | Detalle de caso |
| `Ctrl + 2` | Tab: Evidencias | Detalle de caso |
| `Ctrl + 3` | Tab: Análisis | Detalle de caso |
| `Ctrl + 4` | Tab: Informes | Detalle de caso |
| `Ctrl + 5` | Tab: Cadena de Custodia | Detalle de caso |
| `Ctrl + Tab` | Siguiente tab | Detalle de caso |
| `Ctrl + Shift + Tab` | Tab anterior | Detalle de caso |

### 4.4 Análisis

| Atajo | Acción | Contexto |
|---|---|---|
| `Ctrl + R` | Ejecutar/ejecutar de nuevo análisis | Configuración de módulo |
| `Ctrl + P` | Pausar/reanudar análisis | Análisis en progreso |
| `Ctrl + .` | Detener análisis (con confirmación) | Análisis en progreso |
| `Ctrl + Shift + E` | Exportar resultados | Vista de resultados |
| `Ctrl + Shift + R` | Agregar hallazgo seleccionado al informe | Tabla de hallazgos |

### 4.5 Evidencias

| Atajo | Acción | Contexto |
|---|---|---|
| `Ctrl + Shift + A` | Adquirir nueva evidencia | Detalle de caso / Evidencias |
| `Ctrl + Shift + V` | Verificar integridad de evidencia seleccionada | Detalle evidencia |
| `Ctrl + Shift + C` | Copiar hash de evidencia seleccionada | Detalle evidencia |

### 4.6 Informes

| Atajo | Acción | Contexto |
|---|---|---|
| `Ctrl + S` | Guardar borrador del informe | Editor de informe |
| `Ctrl + Shift + P` | Exportar a PDF | Editor de informe |
| `Ctrl + Shift + H` | Exportar a HTML | Editor de informe |
| `Ctrl + Z` | Deshacer (en editor de narrativa) | Editor de texto |
| `Ctrl + Y` | Rehacer (en editor de narrativa) | Editor de texto |

### 4.7 Implementación Técnica

```
Framework sugerido: 
- React: usar libraries como 'hotkeys-js' o '@tanstack/react-hotkeys'
- Tauri: registrar atajos globales con app-global-shortcut plugin (si needed)

Consideraciones:
- Los atajos NO deben funcionar cuando un input/textarea tiene focus
  (excepto Ctrl+combinations y Escape)
- Mostrar hints de atajos en tooltips de botones
- Modal de ayuda (? o F1) con lista completa de atajos
- Permitir personalización de atajos en Configuración (fase futura)
- Respetar atajos del sistema operativo (no capturar Ctrl+Alt+Del, etc.)
```

---

## 5. Patrones de Interacción Adicionales

### 5.1 Confirmaciones Destructivas

```
Para acciones irreversibles (eliminar caso, cancelar análisis, etc.):

┌─────────────────────────────────────────┐
│  ⚠️ Confirmar eliminación               │
│                                         │
│  ¿Está seguro de que desea eliminar     │
│  el caso FC-2026-0142?                  │
│                                         │
│  Esta acción no se puede deshacer.      │
│  Todas las evidencias y análisis        │
│  asociados serán eliminados.            │
│                                         │
│  Escriba "ELIMINAR" para confirmar:     │
│  ┌─────────────────────────────────┐    │
│  │                                 │    │
│  └─────────────────────────────────┘    │
│                                         │
│         [Cancelar]  [Eliminar] ← disabled│
│                          hasta escribir  │
└─────────────────────────────────────────┘

Niveles de confirmación:
1. Simple:    "¿Confirmar acción?" [Cancelar][Confirmar]
              → Para pausar análisis, cambiar estado, etc.

2. Con texto: Escribir palabra específica
              → Para eliminar casos, evidencias

3. Doble:     Confirmar + re-confirmar
              → Para acciones masivas (eliminar múltiples)
```

### 5.2 Drag & Drop

```
Usos:
- Reordenar secciones del informe
- Arrastrar hallazgos al informe
- Subir archivos (firmware, logs)

Feedback visual:
- Elemento arrastrado: opacity 0.8, scale 1.02, sombra elevated
- Zona de drop válida: border 2px dashed #06a7ef, bg accent-muted
- Zona de drop inválida: border 2px dashed #f04438, bg error-muted
- Placeholder: línea horizontal en punto de inserción
```

### 5.3 Copiar al Portapapeles

```
Para hashes, paths, IDs:

┌─────────────────────────────────────────────┐
│  SHA-256: a1b2c3d4e5f6a7b8c9d0...  [📋]   │
└─────────────────────────────────────────────┘
                                          │
                                     click [📋]
                                          │
                                          ▼
┌─────────────────────────────────────────────┐
│  SHA-256: a1b2c3d4e5f6a7b8c9d0...  [✅]   │  ← 1.5s feedback
└─────────────────────────────────────────────┘  ícono cambia a check
                                              + toast "Hash copiado"

- Feedback inmediato: ícono cambia de Copy → Check (1.5s)
- Toast opcional para confirmación adicional
- Ctrl+Shift+C como atajo alternativo en detalle de evidencia
```

### 5.4 Búsqueda Global (Command Palette)

```
Ctrl+K abre:

┌─────────────────────────────────────────────┐
│  🔍 Buscar casos, evidencias, hallazgos...  │
├─────────────────────────────────────────────┤
│                                             │
│  Recientes:                                 │
│  📁 FC-2026-0142 — Fraude Bancario          │
│  📁 FC-2026-0141 — Robo de Identidad        │
│  🛡 EV-003 — Samsung S23 (FC-0141)          │
│                                             │
│  Acciones:                                  │
│  ⌨️  Nuevo caso                    Ctrl+N   │
│  ⌨️  Nueva evidencia              Ctrl+Sh+A │
│  ⌨️  Ir a Dashboard              Ctrl+Sh+D  │
│  ⌨️  Configuración                Ctrl+,    │
│                                             │
└─────────────────────────────────────────────┘

- Búsqueda fuzzy en casos, evidencias, hallazgos
- Resultados agrupados por tipo (casos, evidencias, acciones)
- Navegación con flechas ↑↓, selección con Enter
- Atajos visibles a la derecha de cada acción
- Cerrar con Escape
- bg: #1a2035, border: 1px solid #2a3148
- max-width: 560px, centrado verticalmente (top 20%)
- Sombra: level 4
```

### 5.5 Notificaciones y Alertas del Sistema

```
Tipos de notificación push (dentro de la app):

1. DETECCIÓN DE DISPOSITIVO
   ┌─────────────────────────────────────────┐
   │ 🔌 Dispositivo detectado           [✕] │
   │ USB: Kingston DataTraveler 64GB         │
   │ [Abrir wizard] [Ignorar]                │
   └─────────────────────────────────────────┘
   → No auto-dismiss, requiere acción

2. ANÁLISIS COMPLETADO
   ┌─────────────────────────────────────────┐
   │ ✅ Análisis completado             [✕] │
   │ Memory Forensics en EV-001              │
   │ 47 hallazgos encontrados                │
   │ [Ver resultados]                        │
   └─────────────────────────────────────────┘
   → Auto-dismiss 10s

3. ALERTA DE INTEGRIDAD
   ┌─────────────────────────────────────────┐
   │ ❌ Alerta de integridad            [✕] │
   │ Hash de EV-002 no coincide              │
   │ Verificación fallida a las 14:30        │
   │ [Ver detalle] [Notificar supervisor]    │
   └─────────────────────────────────────────┘
   → No auto-dismiss, prioridad alta

4. ESPACIO EN DISCO
   ┌─────────────────────────────────────────┐
   │ ⚠️ Espacio bajo                    [✕] │
   │ Quedan 15 GB disponibles en ruta        │
   │ de almacenamiento                       │
   │ [Configurar]                            │
   └─────────────────────────────────────────┘
   → Auto-dismiss 15s
```

---

## 6. Responsive y Breakpoints

```
Aunque es app de escritorio (mínimo 1280px), considerar:

Breakpoint   │ Ancho      │ Ajustes
─────────────┼────────────┼──────────────────────────────────────
Compact      │ 1280-1399  │ Sidebar colapsado (64px), 3 cols stats
Default      │ 1400-1599  │ Sidebar expandido (240px), 4 cols stats
Wide         │ 1600-1919  │ Sidebar + contenido max 1600px
Ultra-wide   │ ≥1920      │ Contenido centrado, max 1600px

Sidebar colapsado (compact):
- Solo iconos visibles (20px)
- Tooltip al hover con nombre de sección
- Toggle para expandir
- Ancho: 64px

Redistribución en compact:
- Stats: 2x2 grid en vez de 4 cols
- Gráfico + casos recientes: stack vertical
- Tablas: columnas menos críticas ocultas (expandibles)
```

---

## 7. Rendimiento Percibido

```
Técnicas para mejorar la percepción de velocidad:

1. SKELETON LOADING
   - Mostrar skeleton inmediatamente al navegar
   - Reemplazar con contenido real cuando esté listo
   - Shimmer animation sutil (1.5s loop)

2. OPTIMISTIC UPDATES
   - Al cambiar estado de caso, actualizar UI inmediatamente
   - Revertir si el backend responde con error
   - Toast de error con opción "Deshacer"

3. PROGRESSIVE LOADING
   - Cargar metadata del caso primero (rápido)
   - Cargar evidencias después (medio)
   - Cargar análisis/hallazgos al cambiar tab (lazy)

4. INSTANT NAVIGATION
   - Sidebar navigation: <100ms (SPA)
   - Precargar datos de caso al hover en lista
   - Cache de vistas recientes (back/forward instantáneo)

5. BACKGROUND OPERATIONS
   - Análisis corren en background (no bloquean UI)
   - Badge con contador en sidebar si análisis termina
   - Usuario puede navegar libremente durante análisis

6. HASH CALCULATION
   - Mostrar progreso de cálculo de hash
   - Calcular SHA-256 y MD5 en paralelo
   - Mostrar cada hash a medida que se completa
```

---

## 8. Errores y Mensajes

### 8.1 Mensajes de Error Amigables

```
ERROR TÉCNICO              → MENSAJE AMIGABLE
───────────────────────────┼──────────────────────────────────────
Disk full                  → "No hay espacio suficiente en disco.
                            Se necesitan X GB. [Libera espacio]
                            [Cambiar ruta]"

Device disconnected        → "El dispositivo fue desconectado
                            durante la adquisición. Los datos
                            hasta el punto de desconexión pueden
                            ser válidos. [Verificar integridad]
                            [Reintentar]"

Hash mismatch              → "⚠️ ALERTA: El hash de la evidencia
                            no coincide con el registrado. Esto
                            puede indicar modificación de datos.
                            No utilice esta evidencia en informes
                            hasta verificar. [Ver detalle]
                            [Notificar supervisor]"

Tool not found             → "La herramienta [nombre] no se
                            encontró en la ruta configurada.
                            [Configurar ruta] [Descargar]"

Permission denied          → "No tiene permisos para acceder al
                            dispositivo. Ejecute la aplicación
                            como administrador. [Ayuda]"

Analysis timeout           → "El análisis excedió el tiempo
                            máximo de ejecución. Los resultados
                            parciales están disponibles.
                            [Ver parciales] [Reintentar con
                            menos plugins]"

Network error              → "Error de conexión. Verifique su
                            red e intente nuevamente. [Reintentar]"
```

### 8.2 Reglas para Mensajes

```
1. NUNCA mostrar stack traces al usuario final
2. Siempre ofrecer una acción siguiente (reintentar, configurar, etc.)
3. Usar lenguaje no técnico en toasts/alertas
4. Detalles técnicos disponibles en "Ver detalles técnicos" (expandible)
5. Errores de integridad siempre en nivel CRÍTICO (no auto-dismiss)
6. Log de errores accesible en Configuración > Logs
```

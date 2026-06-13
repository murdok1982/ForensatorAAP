# ForensatorAAP — Design System

> Plataforma de Forense Digital — Tema Oscuro Profesional
> Versión 0.1.0 | Última actualización: 2026-06-12

---

## 1. Paleta de Colores

### 1.1 Fondos

| Token | Hex | Uso |
|---|---|---|
| `--bg-base` | `#0a0e1a` | Fondo principal de la aplicación |
| `--bg-surface` | `#131825` | Cards, modales, paneles laterales |
| `--bg-elevated` | `#1a2035` | Dropdowns, tooltips, popovers, elementos flotantes |
| `--bg-overlay` | `rgba(10, 14, 26, 0.75)` | Overlay detrás de modales |
| `--bg-input` | `#0f1320` | Fondo de inputs y textareas |
| `--bg-hover` | `#1e2540` | Hover en filas de tabla, items de lista |
| `--bg-active` | `#243050` | Item seleccionado / activo |

### 1.2 Texto

| Token | Hex | Uso | Contraste vs `#0a0e1a` |
|---|---|---|---|
| `--text-primary` | `#e4e7ec` | Títulos, cuerpos principales, labels | 13.2:1 AAA |
| `--text-secondary` | `#98a2b3` | Descripciones, metadata, placeholders | 6.8:1 AA |
| `--text-muted` | `#667085` | Timestamps, hints, texto deshabilitado | 4.0:1 AA (large text) |
| `--text-inverse` | `#0a0e1a` | Texto sobre fondos claros/accent | — |

### 1.3 Accent / Semánticos

| Token | Hex | Uso | Contraste vs `#0a0e1a` |
|---|---|---|---|
| `--accent-primary` | `#06a7ef` | Botones CTA, links, focus rings, iconos activos | 5.1:1 AA |
| `--accent-primary-hover` | `#0590d1` | Hover en elementos accent | 4.5:1 AA |
| `--accent-primary-muted` | `rgba(6, 167, 239, 0.15)` | Fondos de badges, selección suave | — |
| `--color-success` | `#12b76a` | Operaciones exitosas, integridad verificada | 4.6:1 AA |
| `--color-success-muted` | `rgba(18, 183, 106, 0.15)` | Badge success, alertas positivas | — |
| `--color-warning` | `#f79009` | Alertas, análisis en progreso, precaución | 7.3:1 AA |
| `--color-warning-muted` | `rgba(247, 144, 9, 0.15)` | Badge warning | — |
| `--color-error` | `#f04438` | Errores, integridad comprometida, acciones destructivas | 5.0:1 AA |
| `--color-error-muted` | `rgba(240, 68, 56, 0.15)` | Badge error, alertas negativas | — |
| `--color-info` | `#2e90fa` | Información, tooltips, notas | 5.3:1 AA |
| `--color-info-muted` | `rgba(46, 144, 250, 0.15)` | Badge info | — |

### 1.4 Bordes

| Token | Hex | Uso |
|---|---|---|
| `--border-default` | `#2a3148` | Bordes de cards, inputs, tablas |
| `--border-subtle` | `#1e2438` | Separadores, dividers |
| `--border-focus` | `#06a7ef` | Focus ring (2px offset 2px) |
| `--border-error` | `#f04438` | Borde de input con error |

### 1.5 Prioridades de Caso

| Prioridad | Color | Icono | Patrón visual |
|---|---|---|---|
| Crítica | `#f04438` | `AlertTriangle` | Badge rojo + borde izquierdo rojo |
| Alta | `#f79009` | `ArrowUp` | Badge naranja + borde izquierdo naranja |
| Media | `#06a7ef` | `Minus` | Badge cian + borde izquierdo cian |
| Baja | `#667085` | `ArrowDown` | Badge gris + borde izquierdo gris |

> **Accesibilidad**: Nunca usar solo color para indicar estado. Siempre acompañar con icono + texto.

---

## 2. Tipografía

### 2.1 Familias

```css
--font-sans: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
--font-mono: 'JetBrains Mono', 'Fira Code', 'Cascadia Code', 'Consolas', monospace;
```

### 2.2 Escala Tipográfica

| Token | Tamaño | Line-height | Peso | Uso |
|---|---|---|---|---|
| `--text-title` | 28px (1.75rem) | 36px (1.28) | 700 (Bold) | Títulos de página |
| `--text-heading` | 20px (1.25rem) | 28px (1.4) | 600 (Semibold) | Encabezados de sección |
| `--text-small-heading` | 16px (1rem) | 24px (1.5) | 600 (Semibold) | Subtítulos, labels de card |
| `--text-body` | 14px (0.875rem) | 20px (1.43) | 400 (Regular) | Texto general, tablas, formularios |
| `--text-caption` | 12px (0.75rem) | 16px (1.33) | 400 (Regular) | Metadata, timestamps, badges |
| `--text-mono` | 13px (0.8125rem) | 20px (1.54) | 400 (Regular) | Hashes, paths, datos técnicos |
| `--text-mono-sm` | 11px (0.6875rem) | 16px (1.45) | 400 (Regular) | Hashes en tablas compactas |

### 2.3 Reglas Tipográficas

- Hashes SHA-256/MD5 siempre en `--font-mono` con `letter-spacing: 0.02em`
- Paths de archivos siempre en `--font-mono`
- Números en tablas: `font-variant-numeric: tabular-nums`
- No usar `text-transform: uppercase` en textos > 3 palabras (accesibilidad)
- Contraste mínimo: 4.5:1 (texto normal), 3:1 (texto grande ≥18px o ≥14px bold)

---

## 3. Sistema de Espaciado

### 3.1 Base: Grid de 4px

| Token | Valor | Uso típico |
|---|---|---|
| `--space-0` | 0px | — |
| `--space-1` | 4px | Gap entre icono y texto |
| `--space-2` | 8px | Padding interno de badges, gap entre elementos relacionados |
| `--space-3` | 12px | Padding de inputs pequeños, gap en botones compactos |
| `--space-4` | 16px | Padding de cards, gap entre secciones relacionadas |
| `--space-5` | 20px | Padding de modales, gap entre grupos de formulario |
| `--space-6` | 24px | Padding de páginas, gap entre secciones |
| `--space-8` | 32px | Gap entre bloques principales |
| `--space-10` | 40px | Separación de secciones grandes |
| `--space-12` | 48px | Padding de páginas principales |

### 3.2 Layout Grid

```
App Shell:
┌──────────────────────────────────────────────────────────┐
│  Sidebar (240px)  │  Main Content (fluid, min 1040px)   │
│  fixed            │  padding: 32px                       │
│                   │  max-width: 1600px                   │
└──────────────────────────────────────────────────────────┘

Content Grid:
- Columnas: 12
- Gap: 24px
- Margen: 32px

Card Grid:
- Desktop (≥1400px): 4 columnas
- Medium (≥1024px): 3 columnas  
- Compacto: 2 columnas
```

### 3.3 Tamaños de Componentes

| Componente | Altura | Padding H |
|---|---|---|
| Button — sm | 32px | 12px |
| Button — md | 36px | 16px |
| Button — lg | 40px | 20px |
| Input — sm | 32px | 12px |
| Input — md | 36px | 12px |
| Input — lg | 40px | 16px |
| Badge | 22px | 8px |
| Tab trigger | 36px | 16px |
| Table row | 44px | 16px |
| Sidebar item | 36px | 12px |

---

## 4. Componentes

### 4.1 Botones

#### Variantes

```
[Primary]     bg: #06a7ef    text: #0a0e1a    hover: #0590d1
[Secondary]   bg: transparent text: #e4e7ec   border: #2a3148   hover-bg: #1a2035
[Ghost]       bg: transparent text: #98a2b3   hover-bg: #1a2035  hover-text: #e4e7ec
[Danger]      bg: #f04438    text: #ffffff    hover: #d92d20
[Success]     bg: #12b76a    text: #ffffff    hover: #0da15c
```

#### Estados

```
[Default]  opacity: 1
[Hover]    transition: 150ms ease
[Focus]    ring: 2px solid #06a7ef, ring-offset: 2px, ring-offset-color: #0a0e1a
[Active]   scale: 0.98, transition: 100ms
[Disabled] opacity: 0.4, cursor: not-allowed, pointer-events: none
[Loading]  spinner 16px a la izquierda, texto "Procesando..."
```

#### Tamaños

```
sm: h-8  px-3  text-xs  gap-1.5  icon: 14px
md: h-9  px-4  text-sm  gap-2    icon: 16px
lg: h-10 px-5  text-sm  gap-2    icon: 20px
```

#### Icono + Texto

```
[🔍 Analizar]     ← Icono a la izquierda (acción principal)
[Exportar 📥]     ← Icono a la derecha (acción secundaria)
[🗑]              ← Solo icono (tooltip obligatorio: aria-label)
```

### 4.2 Inputs

#### Text Input

```
┌─────────────────────────────────────────┐
│ Label (text-sm, text-secondary)         │
│ ┌─────────────────────────────────────┐ │
│ │ 🔍 Placeholder text...              │ │
│ └─────────────────────────────────────┘ │
│ Helper text (text-xs, text-muted)       │
└─────────────────────────────────────────┘

Estados:
- Default:   border: #2a3148
- Hover:     border: #3a4158
- Focus:     border: #06a7ef, ring: 0 0 0 3px rgba(6,167,239,0.2)
- Error:     border: #f04438, ring: 0 0 0 3px rgba(240,68,56,0.2)
             + mensaje de error debajo en text-xs color-error
- Disabled:  opacity: 0.5, bg: #0f1320
- Readonly:  bg: #0f1320, border: #1e2438
```

#### Textarea

```
- Min-height: 80px
- Resize: vertical
- Mismos estados que Text Input
- Padding: 12px
- Font: --font-sans (o --font-mono para campos técnicos)
```

#### Select / Dropdown

```
┌─────────────────────────────────────┐
│ Seleccionar módulo de análisis  ▼  │
└─────────────────────────────────────┘
         ↓ al hacer click
┌─────────────────────────────────────┐
│ ✓ Disk Imaging                      │  ← seleccionado
│   Memory Forensics                  │
│   Mobile Forensics                  │
│ ─────────────────────────────────── │  ← separator
│   Network Forensics                 │
│   Log Analysis                      │
│   Firmware Analysis                 │
└─────────────────────────────────────┘

- bg: #1a2035
- border: #2a3148
- item-hover: bg #1e2540
- item-selected: bg rgba(6,167,239,0.15), text: #06a7ef
- max-height: 300px, overflow-y: auto
- Animación: fade-in 150ms + slide-down 150ms
```

#### Checkbox

```
┌──────┐
│  ✓   │  checked:   bg #06a7ef, border #06a7ef, check #0a0e1a
│      │  unchecked: bg transparent, border #2a3148
│  ─   │  indeterminate: bg #06a7ef, border #06a7ef, dash #0a0e1a
└──────┘
- Tamaño: 16x16px
- Border-radius: 4px
- Focus: ring 2px #06a7ef offset 2px
- Label a la derecha, cursor pointer
```

#### Toggle / Switch

```
Estado OFF:  bg #2a3148, thumb #98a2b3
Estado ON:   bg #06a7ef, thumb #ffffff
- Tamaño: 40x22px
- Thumb: 18px diámetro
- Transición: 200ms ease
```

### 4.3 Cards

#### Stat Card (Dashboard)

```
┌─────────────────────────────┐
│  📁  Casos Activos          │  ← icon 20px + label (text-caption, text-secondary)
│                             │
│  24                         │  ← valor (text-title, text-primary)
│  ▲ 12% vs. mes anterior     │  ← delta (text-caption, color-success o color-error)
└─────────────────────────────┘

- bg: #131825
- border: 1px solid #2a3148
- border-radius: 8px
- padding: 20px
- hover: border-color #3a4158, transition 150ms
```

#### Info Card (Detalle)

```
┌─────────────────────────────────────────────┐
│  Título de la sección                  [⋮]  │  ← header con action menu
│ ─────────────────────────────────────────── │
│  Campo 1:    Valor                          │
│  Campo 2:    Valor                          │
│  Hash:       a1b2c3d4... [📋]              │  ← mono font + copy button
└─────────────────────────────────────────────┘

- bg: #131825
- border: 1px solid #2a3148
- border-radius: 8px
- padding: 20px
- header-border-bottom: 1px solid #2a3148
```

### 4.4 Tablas de Datos

```
┌─────┬──────────────┬──────────┬──────────┬─────────┬────────┐
│  ☐  │ Caso         │ Prior.   │ Estado   │ Fecha   │ Acc.   │
├─────┼──────────────┼──────────┼──────────┼─────────┼────────┤
│  ☐  │ FC-2026-0142 │ 🔴 Crít. │ En anál. │ 12/06   │ [⋮]   │
│  ☐  │ FC-2026-0141 │ 🟠 Alta  │ Pendiente│ 11/06   │ [⋮]   │
│  ☐  │ FC-2026-0140 │ 🔵 Media │ Complet. │ 10/06   │ [⋮]   │
│  ☐  │ FC-2026-0139 │ ⚪ Baja  │ Archiv.  │ 09/06   │ [⋮]   │
└─────┴──────────────┴──────────┴──────────┴─────────┴────────┘
  ↑ checkbox    ↑ icono+color   ↑ badge    ↑ mono   ↑ icon btn
  (selección)   (no solo color)              font

- Row height: 44px
- Hover: bg #1e2540
- Selected: bg rgba(6,167,239,0.08), border-left: 2px solid #06a7ef
- Striped: cada fila par bg #111622
- Header: bg #0f1320, text-secondary, text-caption, uppercase, sticky top
- Columnas alineadas: texto izq, números der, fechas centro
- Sort indicator: flecha ↑↓ junto al nombre de columna
- Empty state: ilustración + "No hay casos que mostrar" + botón "Crear caso"
- Loading: skeleton rows (6 filas con shimmer animation)
```

### 4.5 Tabs

```
[General]  [Evidencias (3)]  [Análisis]  [Informes]  [Cadena de Custodia]
────────── ────────────────── ────────── ────────── ──────────────────────
                                                            ← active: text #06a7ef,
                                                               border-bottom 2px #06a7ef
                                                  ← inactive: text #98a2b3,
                                                               hover text #e4e7ec
                                                  ← badge count: bg #1a2035, text #98a2b3

- Altura del trigger: 36px
- Gap entre tabs: 24px
- Border-bottom del container: 1px solid #2a3148
- Contenido: padding-top 20px
- Transición de contenido: fade 150ms
```

### 4.6 Badges

```
Variantes:
[Success]  bg: rgba(18,183,106,0.15)  text: #12b76a  border: rgba(18,183,106,0.3)
[Warning]  bg: rgba(247,144,9,0.15)   text: #f79009  border: rgba(247,144,9,0.3)
[Error]    bg: rgba(240,68,56,0.15)   text: #f04438  border: rgba(240,68,56,0.3)
[Info]     bg: rgba(46,144,250,0.15)  text: #2e90fa  border: rgba(46,144,250,0.3)
[Neutral]  bg: rgba(102,112,133,0.15) text: #98a2b3  border: rgba(102,112,133,0.3)
[Accent]   bg: rgba(6,167,239,0.15)   text: #06a7ef  border: rgba(6,167,239,0.3)

Tamaño:
- h: 22px, px: 8px, text: 12px, border-radius: 9999px
- Con icono: gap 4px, icon 12px

Estados de caso:
- Abierto:      badge Info "Abierto"
- En análisis:  badge Warning "En análisis" + spinner
- Completado:   badge Success "Completado" + check
- Archivado:    badge Neutral "Archivado"
- Cerrado:      badge Neutral "Cerrado"
```

### 4.7 Modales / Diálogos

```
┌─────────────────────────────────────────────────────┐
│  Overlay: rgba(10, 14, 26, 0.75) + blur(4px)       │
│                                                     │
│  ┌───────────────────────────────────────────┐      │
│  │  Título del Modal                    [✕]  │      │
│  │ ───────────────────────────────────────── │      │
│  │                                           │      │
│  │  Contenido del modal...                   │      │
│  │  (scroll interno si excede max-height)    │      │
│  │                                           │      │
│  │ ───────────────────────────────────────── │      │
│  │                    [Cancelar]  [Confirmar] │      │
│  └───────────────────────────────────────────┘      │
└─────────────────────────────────────────────────────┘

Tamaños:
- sm: max-w 400px  (confirmaciones simples)
- md: max-w 560px  (formularios)
- lg: max-w 720px  (formularios complejos, wizards)
- xl: max-w 960px  (vistas de detalle, previews)
- full: max-w calc(100vw - 64px), max-h calc(100vh - 64px)

Animación:
- Entrada: scale(0.95) opacity(0) → scale(1) opacity(1), 200ms ease-out
- Salida:  scale(1) opacity(1) → scale(0.95) opacity(0), 150ms ease-in
- Overlay: fade 200ms

Reglas:
- Focus trap obligatorio
- Cerrar con Escape
- Cerrar con click en overlay (excepto formularios con datos sin guardar → confirmar)
- Padding: 24px (sm/md), 32px (lg/xl)
- Border-radius: 12px
- bg: #131825, border: 1px solid #2a3148
- Sombra: 0 20px 60px rgba(0,0,0,0.5)
```

### 4.8 Tooltips

```
- bg: #1a2035
- text: #e4e7ec
- border: 1px solid #2a3148
- border-radius: 6px
- padding: 6px 10px
- text: 12px
- max-width: 280px
- Delay: 300ms show, 150ms hide
- Animación: fade 150ms
- Flecha: 6px, mismo bg
- Posición: preferida top, fallback bottom
```

### 4.9 Notificaciones / Toasts

```
┌─────────────────────────────────────────────┐
│  ✅  Evidencia adquirida exitosamente   [✕] │  ← success
│  ⚠️  Análisis completado con 3 alertas [✕] │  ← warning
│  ❌  Error al verificar integridad      [✕] │  ← error
│  ℹ️  Nuevo caso asignado                [✕] │  ← info
└─────────────────────────────────────────────┘

- Posición: bottom-right, gap 8px
- bg: #1a2035
- border-left: 3px solid (color semántico)
- border-radius: 8px
- padding: 12px 16px
- max-width: 400px
- Auto-dismiss: 5s (success/info), manual (warning/error)
- Animación: slide-in-right 200ms, slide-out-right 150ms
- Icono: 20px, color semántico
```

### 4.10 Breadcrumbs

```
🏠 Inicio  /  Casos  /  FC-2026-0142  /  Evidencias

- Separador: ChevronRight 14px, color #667085
- Item activo: text-primary, no link
- Items anteriores: text-secondary, hover text-primary, link
- text: 14px
- Gap: 8px
```

---

## 5. Patrones de Diseño

### 5.1 Formularios

#### Layout de Formulario

```
┌─────────────────────────────────────────────┐
│  Nuevo Caso Forense                         │
│  Complete los datos para abrir un nuevo caso│
│                                             │
│  Número de caso *                           │
│  ┌─────────────────────────────────────┐    │
│  │ FC-2026-                            │    │  ← auto-generado, editable
│  └─────────────────────────────────────┘    │
│                                             │
│  Título *                                   │
│  ┌─────────────────────────────────────┐    │
│  │                                     │    │
│  └─────────────────────────────────────┘    │
│                                             │
│  ┌──────────────────┐ ┌──────────────────┐  │
│  │ Prioridad *    ▼ │ │ Asignado a *   ▼ │  │  ← 2 columnas
│  └──────────────────┘ └──────────────────┘  │
│                                             │
│  Descripción                                │
│  ┌─────────────────────────────────────┐    │
│  │                                     │    │
│  │                                     │    │
│  └─────────────────────────────────────┘    │
│                                             │
│  * Campos obligatorios                      │
│                                             │
│                      [Cancelar]  [Crear Caso]│
└─────────────────────────────────────────────┘

Reglas:
- Labels siempre visibles arriba del input (nunca floating labels)
- Campos obligatorios marcados con asterisco rojo + nota al pie
- Validación inline en tiempo real (onBlur)
- Mensajes de error debajo del input en text-xs color-error
- Agrupar campos relacionados visualmente (fieldset)
- Ancho de campos: full-width en mobile, proporcional al contenido en desktop
- Submit button: primary, alineado a la derecha
- Cancel button: ghost/secondary, a la izquierda del submit
- Soporte Enter para submit (excepto textareas)
```

### 5.2 Tablas de Datos (Avanzado)

```
Funcionalidades:
- Ordenamiento por columna (click en header)
- Filtros por columna (icono funnel en header)
- Búsqueda global (input arriba de la tabla)
- Selección múltiple (checkboxes)
- Acciones en lote (barra flotante al seleccionar)
- Paginación o scroll virtual (según volumen)
- Columnas redimensionables (drag en borde de header)
- Rows expandibles (chevron para detalle inline)

Barra de acciones en lote:
┌─────────────────────────────────────────────────────┐
│  ☑ 3 evidencias seleccionadas                       │
│  [Analizar]  [Exportar]  [Cambiar estado]  [🗑 Elim]│
└─────────────────────────────────────────────────────┘
  bg: #1a2035, border: 1px solid #06a7ef, sticky top

Paginación:
[◀ Anterior]  1  2  3  ...  12  [Siguiente ▶]    20 / página ▼

Empty State:
┌─────────────────────────────────────┐
│              📋                     │
│     No hay evidencias registradas   │
│     Adquiera una nueva evidencia    │
│     para comenzar el análisis       │
│                                     │
│     [+ Adquirir Evidencia]          │
└─────────────────────────────────────┘

Loading State (Skeleton):
┌─────┬──────────────┬──────────┬──────────┬─────────┐
│ ░░░ │ ░░░░░░░░░░░░ │ ░░░░░░░░ │ ░░░░░░░░ │ ░░░░░░░ │
│ ░░░ │ ░░░░░░░░░░░░ │ ░░░░░░░░ │ ░░░░░░░░ │ ░░░░░░░ │
│ ░░░ │ ░░░░░░░░░░░░ │ ░░░░░░░░ │ ░░░░░░░░ │ ░░░░░░░ │
└─────┴──────────────┴──────────┴──────────┴─────────┘
  Shimmer: gradiente animado 1.5s infinite
```

### 5.3 Timeline / Cadena de Custodia

```
Vertical Timeline:
    ●  2026-06-12 09:15:32 UTC                     ← nodo activo (accent)
    │  Adquisición de evidencia
    │  Agent: María García (Badge #4521)
    │  Hash SHA-256: a1b2c3d4e5f6...
    │  ✅ Integridad verificada
    │
    ●  2026-06-12 10:30:00 UTC                     ← nodo completado (success)
    │  Transferencia al laboratorio
    │  Agent: Carlos López (Badge #3287)
    │  Hash SHA-256: a1b2c3d4e5f6...
    │  ✅ Integridad verificada
    │
    ●  2026-06-12 14:00:15 UTC                     ← nodo en progreso (warning)
    │  Análisis Disk Imaging en curso
    │  System: ForensatorAAP
    │  Progreso: 67%
    │  ⏳ Pendiente de verificación
    │
    ○  Siguiente paso esperado                       ← nodo futuro (muted)
    │  Generación de informe

Nodos:
- Activo:     12px, bg #06a7ef, ring 4px rgba(6,167,239,0.3)
- Completado: 12px, bg #12b76a, ring 4px rgba(18,183,106,0.2)
- Warning:    12px, bg #f79009, ring 4px rgba(247,144,9,0.2)
- Error:      12px, bg #f04438, ring 4px rgba(240,68,56,0.2)
- Futuro:     10px, bg transparent, border 2px #2a3148

Línea conectora: 2px solid #2a3148
Card de evento: bg #131825, border #2a3148, padding 16px, ml 24px
```

### 5.4 Wizard (Multi-paso)

```
Paso 1 de 4: Selección de evidencia
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

  ① Evidencia  ───  ② Configuración  ───  ③ Análisis  ───  ④ Resultados
  ● activo         ○ pendiente            ○ pendiente        ○ pendiente

Stepper horizontal:
- Círculo 28px con número o check
- Línea conectora 2px
- Activo: bg #06a7ef, text #0a0e1a
- Completado: bg #12b76a, check blanco
- Pendiente: bg transparent, border #2a3148, text #667085
- Label debajo: 12px

Contenido del paso:
┌─────────────────────────────────────────────┐
│                                             │
│  [Contenido específico del paso]            │
│                                             │
│                                             │
├─────────────────────────────────────────────┤
│  [← Anterior]            [Siguiente →]      │  ← footer del wizard
└─────────────────────────────────────────────┘

Reglas:
- No permitir saltar pasos (solo avanzar secuencialmente)
- Validar antes de avanzar
- Datos se conservan al retroceder
- Confirmación antes de cancelar wizard con datos
- En pasos de análisis: no permitir retroceder hasta completar
```

### 5.5 Progress / Análisis en Curso

```
┌─────────────────────────────────────────────┐
│  Disk Imaging — Evidencia EV-001            │
│                                             │
│  ████████████████████░░░░░░░░░░  67%        │
│  12.4 GB / 18.5 GB — ETA: 8 min 32 seg     │
│                                             │
│  ┌─ Log en tiempo real ──────────────────┐  │
│  │ [09:15:32] Iniciando adquisición...    │  │
│  │ [09:15:33] Lectura de sector 0         │  │
│  │ [09:15:34] Sector 0-2048 completado    │  │
│  │ [09:16:01] Verificando integridad...   │  │
│  │ [09:16:02] █                           │  │  ← cursor parpadeante
│  └────────────────────────────────────────┘  │
│                                             │
│  [Pausar]  [Cancelar]                       │
└─────────────────────────────────────────────┘

Barra de progreso:
- h: 8px, border-radius: 4px
- bg: #1a2035
- fill: gradiente #06a7ef → #2e90fa
- Animación fill: 300ms ease
- Striped animation cuando está activo (optional)

Log panel:
- bg: #0a0e1a
- font: --font-mono, 12px
- max-height: 200px, overflow-y: auto
- Auto-scroll al final
- Timestamps en text-muted
- Errores en color-error
```

### 5.6 Empty States

```
Cada vista debe tener un empty state con:
1. Icono ilustrativo (48px, color muted)
2. Título descriptivo (text-heading)
3. Descripción breve (text-body, text-secondary)
4. CTA principal (botón primary)
5. CTA secundario opcional (link)

Ejemplos:
- Sin casos:       "No hay casos registrados" → [Crear primer caso]
- Sin evidencias:  "No hay evidencias en este caso" → [Adquirir evidencia]
- Sin análisis:    "No se han ejecutado análisis" → [Iniciar análisis]
- Sin hallazgos:   "El análisis no encontró hallazgos" → (solo info)
- Sin informes:    "No hay informes generados" → [Crear informe]
- Búsqueda vacía:  "No se encontraron resultados para '...'" → [Limpiar filtros]
```

---

## 6. Iconografía (Lucide React)

### 6.1 Navegación Principal

| Icono | Nombre Lucide | Uso |
|---|---|---|
| `LayoutDashboard` | `layout-dashboard` | Dashboard principal |
| `FolderOpen` | `folder-open` | Gestión de casos |
| `Shield` | `shield` | Evidencias |
| `HardDrive` | `hard-drive` | Disk Imaging |
| `Cpu` | `cpu` | Memory Forensics |
| `Smartphone` | `smartphone` | Mobile Forensics |
| `Network` | `network` | Network Forensics |
| `ScrollText` | `scroll-text` | Log Analysis |
| `CircuitBoard` | `circuit-board` | Firmware Analysis |
| `FileText` | `file-text` | Informes |
| `Settings` | `settings` | Configuración |

### 6.2 Acciones

| Icono | Nombre Lucide | Uso |
|---|---|---|
| `Plus` | `plus` | Crear / Agregar |
| `Search` | `search` | Buscar |
| `Filter` | `filter` | Filtrar |
| `SortAsc` | `sort-asc` | Ordenar ascendente |
| `SortDesc` | `sort-desc` | Ordenar descendente |
| `Download` | `download` | Exportar / Descargar |
| `Upload` | `upload` | Importar / Subir |
| `Copy` | `copy` | Copiar al portapapeles |
| `Check` | `check` | Confirmar / Verificado |
| `X` | `x` | Cerrar / Cancelar |
| `Trash2` | `trash-2` | Eliminar |
| `Edit` | `edit` | Editar |
| `Eye` | `eye` | Ver / Preview |
| `Play` | `play` | Iniciar análisis |
| `Pause` | `pause` | Pausar |
| `Square` | `square` | Detener |
| `RefreshCw` | `refresh-cw` | Recargar / Reintentar |
| `ExternalLink` | `external-link` | Abrir externo |
| `MoreHorizontal` | `more-horizontal` | Menú de acciones |
| `ChevronRight` | `chevron-right` | Expandir / Breadcrumb sep |
| `ChevronDown` | `chevron-down` | Dropdown indicator |

### 6.3 Estados y Semánticos

| Icono | Nombre Lucide | Uso |
|---|---|---|
| `AlertTriangle` | `alert-triangle` | Prioridad crítica / Warning |
| `AlertCircle` | `alert-circle` | Error / Alerta |
| `CheckCircle` | `check-circle` | Éxito / Integridad OK |
| `XCircle` | `x-circle` | Error / Integridad fallida |
| `Info` | `info` | Información |
| `Clock` | `clock` | Timestamp / Pendiente |
| `Loader` | `loader` | Cargando / En progreso |
| `ShieldCheck` | `shield-check` | Custodia verificada |
| `ShieldAlert` | `shield-alert` | Custodia comprometida |
| `Lock` | `lock` | Bloqueado / Seguro |
| `Unlock` | `unlock` | Desbloqueado |

### 6.4 Datos / Evidencia

| Icono | Nombre Lucide | Uso |
|---|---|---|
| `Hash` | `hash` | Hash / Identificador |
| `Fingerprint` | `fingerprint` | Integridad / Identidad |
| `Link` | `link` | Cadena de custodia |
| `FileSearch` | `file-search` | Análisis de archivos |
| `Database` | `database` | Base de datos / Storage |
| `Image` | `image` | Imagen de disco |
| `Wifi` | `wifi` | Red / Conectividad |
| `Usb` | `usb` | Dispositivo USB |
| `SmartphoneNfc` | `smartphone-nfc` | NFC / Mobile |
| `Terminal` | `terminal` | Consola / Log |

### 6.5 Reglas de Iconografía

- Tamaño por defecto: 20px (`size={20}`)
- Tamaño en botones sm / badges: 14-16px
- Tamaño en navegación: 20px
- Tamaño en empty states: 48px
- Stroke width: 1.5 (`strokeWidth={1.5}`)
- Color: heredar `currentColor` salvo indicación semántica
- Siempre acompañar con `aria-label` cuando el icono es autoexclamativo (sin texto)
- Espaciado icono-texto: `gap: 8px` (md), `gap: 6px` (sm)

---

## 7. Accesibilidad (WCAG 2.1 AA)

### 7.1 Contraste de Colores

| Combinación | Ratio | Cumple |
|---|---|---|
| `#e4e7ec` on `#0a0e1a` (primary text on base) | 13.2:1 | AAA |
| `#98a2b3` on `#0a0e1a` (secondary text on base) | 6.8:1 | AA |
| `#06a7ef` on `#0a0e1a` (accent on base) | 5.1:1 | AA |
| `#06a7ef` on `#131825` (accent on surface) | 4.7:1 | AA |
| `#12b76a` on `#0a0e1a` (success on base) | 4.6:1 | AA |
| `#f79009` on `#0a0e1a` (warning on base) | 7.3:1 | AA |
| `#f04438` on `#0a0e1a` (error on base) | 5.0:1 | AA |
| `#0a0e1a` on `#06a7ef` (text on accent btn) | 5.1:1 | AA |

### 7.2 Focus States

```css
/* Focus visible ring — obligatorio en todos los elementos interactivos */
:focus-visible {
  outline: 2px solid #06a7ef;
  outline-offset: 2px;
}

/* Para elementos dentro de superficies oscuras */
:focus-visible {
  box-shadow: 0 0 0 3px rgba(6, 167, 239, 0.3);
}

/* NUNCA remover focus sin reemplazo */
/* :focus { outline: none } ← PROHIBIDO */
```

### 7.3 Navegación por Teclado

- Todos los elementos interactivos alcanzables con Tab
- Orden de tabulación lógico (siguiente visual)
- Skip link al inicio: "Saltar al contenido principal"
- Trap de focus en modales
- Escape cierra modales, dropdowns, toasts
- Arrow keys en menus, tabs, dropdowns
- Enter/Space activan botones
- `roving tabindex` en grupos de radio/tabs

### 7.4 ARIA Labels Requeridos

| Elemento | ARIA |
|---|---|
| Icono sin texto | `aria-label="Descripción"` |
| Tabla | `role="table"`, headers con `scope="col"` |
| Tab | `role="tablist"`, `role="tab"`, `aria-selected`, `aria-controls` |
| Tab panel | `role="tabpanel"`, `aria-labelledby` |
| Modal | `role="dialog"`, `aria-modal="true"`, `aria-labelledby` |
| Toast | `role="alert"`, `aria-live="polite"` |
| Progress bar | `role="progressbar"`, `aria-valuenow`, `aria-valuemin`, `aria-valuemax` |
| Badge | `aria-label` si no es redundante con texto adyacente |
| Sidebar nav | `role="navigation"`, `aria-label="Navegación principal"` |
| Breadcrumb | `nav aria-label="Breadcrumb"`, `aria-current="page"` en activo |

### 7.5 Daltonismo

- **Nunca usar solo color** para indicar estado, prioridad o tipo
- Siempre acompañar con: icono + texto + color
- Los patrones de borde izquierdo (prioridades) son distinguibles sin color
- Los iconos de estado (check, warning, error) son reconocibles sin color
- Probar con simuladores de deuteranopía, protanopía, tritanopía

### 7.6 Motion

```css
/* Respetar preferencia de movimiento reducido */
@media (prefers-reduced-motion: reduce) {
  *, *::before, *::after {
    animation-duration: 0.01ms !important;
    animation-iteration-count: 1 !important;
    transition-duration: 0.01ms !important;
  }
}
```

- Animaciones: 150-200ms máximo
- Sin animaciones parallax o de fondo distractoras
- Skeleton loading en lugar de spinners grandes
- Transiciones solo en propiedades necesarias (opacity, transform)

---

## 8. Layouts por Vista

### 8.1 App Shell (común a todas las vistas)

```
┌──────────────────────────────────────────────────────────────────────┐
│ ┌──────────┐ ┌─────────────────────────────────────────────────────┐│
│ │          │ │ [Skip to content]                                    ││
│ │  LOGO    │ │ ┌─────────────────────────────────────────────────┐  ││
│ │  Foren-  │ │ │ 🔍 Buscar casos, evidencias...     Ctrl+K      │  ││
│ │  sator   │ │ └─────────────────────────────────────────────────┘  ││
│ │  AAP     │ ├─────────────────────────────────────────────────────┤│
│ │          │ │ 🏠 / Casos / FC-2026-0142 / Evidencias              ││
│ │ ─────── │ ├─────────────────────────────────────────────────────┤│
│ │          │ │                                                     ││
│ │ 📊 Dash  │ │              CONTENIDO PRINCIPAL                    ││
│ │ 📁 Casos│ │                                                     ││
│ │ 🛡 Evid.│ │              (ver layouts específicos)               ││
│ │ ─────── │ │                                                     ││
│ │ 💾 Disk  │ │                                                     ││
│ │ 🧠 Mem  │ │                                                     ││
│ │ 📱 Mob  │ │                                                     ││
│ │ 🌐 Net  │ │                                                     ││
│ │ 📜 Logs │ │                                                     ││
│ │ 🔧 Firm │ │                                                     ││
│ │ ─────── │ │                                                     ││
│ │ 📄 Inform│ │                                                     ││
│ │ ⚙️ Conf │ │                                                     ││
│ │          │ │                                                     ││
│ │ ─────── │ │                                                     ││
│ │ 👤 User  │ │                                                     ││
│ │ Badge    │ │                                                     ││
│ │ #4521   │ │                                                     ││
│ └──────────┘ └─────────────────────────────────────────────────────┘│
└──────────────────────────────────────────────────────────────────────┘

Sidebar: 240px, bg #0f1320, border-right 1px solid #1e2438
  - Logo: 40px height, padding 16px
  - Secciones separadas por divider 1px #1e2438
  - Items: h 36px, px 12px, gap 12px (icon-text), radius 6px
  - Item activo: bg rgba(6,167,239,0.12), text #06a7ef, border-left 2px #06a7ef
  - Item hover: bg #1a2035
  - Collapsible: 64px (solo iconos) con toggle

Topbar:
  - Search bar: max-w 480px, centrado, bg #131825, border #2a3148
  - Atajo Ctrl+K visible como hint
  - Breadcrumbs debajo del search
  - h total topbar: 80px (40px search + 40px breadcrumb)

Content area:
  - padding: 32px
  - max-width: 1600px
  - overflow-y: auto (scroll independiente del sidebar)
```

### 8.2 Dashboard

```
┌─────────────────────────────────────────────────────────────┐
│ Dashboard                                            [+ Caso]│
│                                                             │
│ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐        │
│ │ 📁 24    │ │ 🛡 12    │ │ 🔄 3     │ │ ✅ 8     │        │
│ │ Casos    │ │ Evid.    │ │ Análisis │ │ Complet. │        │
│ │ Activos  │ │ Pend.    │ │ En curso │ │ Hoy      │        │
│ │ ▲ 12%   │ │ ▼ 3     │ │          │ │ ▲ 33%   │        │
│ └──────────┘ └──────────┘ └──────────┘ └──────────┘        │
│                                                             │
│ ┌────────────────────────────────┐ ┌──────────────────────┐ │
│ │ Actividad — Últimos 30 días    │ │ Casos Recientes      │ │
│ │                                │ │                      │ │
│ │  [Gráfico de barras/área]     │ │ FC-0142 🔴 En anál.  │ │
│ │  ▂▅▇█▆▅▃▂▁▂▃▅▇██▇▅▃▂▁▁▂▃▅▇█│ │ FC-0141 🟠 Pendiente │ │
│ │                                │ │ FC-0140 🔵 Complet.  │ │
│ │  Lun Mar Mié Vie Dom          │ │ FC-0139 ⚪ Archivado  │ │
│ │                                │ │ FC-0138 ⚪ Cerrado    │ │
│ │                                │ │                      │ │
│ │                                │ │ [Ver todos →]        │ │
│ └────────────────────────────────┘ └──────────────────────┘ │
│                                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ Accesos Rápidos a Módulos                               │ │
│ │ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌───────┐ ┌──────┐│
│ │ │💾 Disk │ │🧠 Mem  │ │📱 Mob  │ │🌐 Net  │ │📜 Log│ │🔧 Fir││
│ │ │Imaging │ │Foren.  │ │Foren.  │ │Foren.  │ │Analys.│ │Analys││
│ │ └────────┘ └────────┘ └────────┘ └────────┘ └───────┘ └──────┘│
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘

Grid: 4 columnas para stats, 2 columnas (2:1) para gráfico+casos
Gap: 24px entre todos los elementos
```

### 8.3 Lista de Casos

```
┌─────────────────────────────────────────────────────────────┐
│ Casos Forenses                                       [+ Nuevo]│
│                                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ 🔍 Buscar...    │ Estado ▼ │ Prior. ▼ │ Fecha ▼ │ Examinador ▼│
│ └─────────────────────────────────────────────────────────┘ │
│                                                             │
│ ┌─────┬────────────┬──────────┬─────────┬────────┬───────┐ │
│ │  ☐  │ # Caso     │ Prior.   │ Estado  │ Fecha  │ Acc.  │ │
│ ├─────┼────────────┼──────────┼─────────┼────────┼───────┤ │
│ │  ☐  │ FC-0142    │ 🔴 Crít. │ 🔶 Anál.│ 12/06  │ [⋮]  │ │
│ │     │ Fraude ban.│          │         │        │       │ │
│ ├─────┼────────────┼──────────┼─────────┼────────┼───────┤ │
│ │  ☐  │ FC-0141    │ 🟠 Alta  │ ⏳ Pend.│ 11/06  │ [⋮]  │ │
│ │     │ Robo iden. │          │         │        │       │ │
│ ├─────┼────────────┼──────────┼─────────┼────────┼───────┤ │
│ │  ☐  │ FC-0140    │ 🔵 Media │ ✅ Comp.│ 10/06  │ [⋮]  │ │
│ │     │ Anál. red  │          │         │        │       │ │
│ └─────┴────────────┴──────────┴─────────┴────────┴───────┘ │
│                                                             │
│ [◀ Anterior]  1  2  3  ...  8  [Siguiente ▶]   20 / página │
└─────────────────────────────────────────────────────────────┘
```

### 8.4 Detalle de Caso

```
┌─────────────────────────────────────────────────────────────┐
│ ← Volver a Casos                                            │
│                                                             │
│ FC-2026-0142 — Fraude Bancario Internacional        🔴 Crítica│
│ Examinador: María García (#4521) | Creado: 12/06/2026      │
│                                                             │
│ [General] [Evidencias (3)] [Análisis] [Informes] [Custodia]│
│ ─────────────────────────────────────────────────────────── │
│                                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ TAB: GENERAL                                            │ │
│ │                                                         │ │
│ │ ┌─────────────────────┐ ┌─────────────────────────────┐ │ │
│ │ │ Información         │ │ Timeline del Caso            │ │ │
│ │ │                     │ │                              │ │ │
│ │ │ Número: FC-0142     │ │ ● 12/06 09:00 Caso creado   │ │ │
│ │ │ Tipo: Fraude        │ │ ● 12/06 09:15 Evidencia #1  │ │ │
│ │ │ Prioridad: Crítica  │ │ ● 12/06 10:30 Análisis ini. │ │ │
│ │ │ Estado: En análisis │ │ ○ 12/06 14:00 Informe pend. │ │ │
│ │ │ Juzgado: J-42       │ │                              │ │ │
│ │ │                     │ │                              │ │ │
│ │ └─────────────────────┘ └─────────────────────────────┘ │ │
│ │                                                         │ │
│ │ ┌─────────────────────────────────────────────────────┐ │ │
│ │ │ Notas del Examinador                                │ │ │
│ │ │ ┌─────────────────────────────────────────────────┐ │ │ │
│ │ │ │ Texto de notas...                               │ │ │ │
│ │ │ └─────────────────────────────────────────────────┘ │ │ │
│ │ └─────────────────────────────────────────────────────┘ │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

### 8.5 Detalle de Evidencia

```
┌─────────────────────────────────────────────────────────────┐
│ ← Volver a FC-2026-0142 > Evidencias                        │
│                                                             │
│ 🛡 EV-001 — Disco Duro Dell Latitude 5520           ✅ Verif.│
│                                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ Metadatos                                               │ │
│ │                                                         │ │
│ │ Tipo:           Disco físico (SATA, 500GB)              │ │
│ │ Formato imagen: E01 (EnCase)                            │ │
│ │ Tamaño:         468 GB                                  │ │
│ │ Fecha adquis.:  2026-06-12 09:15:32 UTC                 │ │
│ │ Adquirido por:  María García (Badge #4521)              │ │
│ │ Herramienta:    dd / ForensatorAAP                      │ │
│ │                                                         │ │
│ │ Hash SHA-256:  a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d6... [📋]│ │
│ │ Hash MD5:      7f8a9b0c1d2e3f4a5b6c7d8e9f0a1b2c    [📋]│ │
│ │                                                         │ │
│ │ Estado:         ✅ Hash verificado — Integridad OK      │ │
│ └─────────────────────────────────────────────────────────┘ │
│                                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ Cadena de Custodia                                      │ │
│ │                                                         │ │
│ │ ● 12/06 09:15 Adquisición — M. García                  │ │
│ │ │ SHA-256: a1b2c3... ✅                                 │ │
│ │ ● 12/06 10:30 Transferencia lab. — C. López            │ │
│ │ │ SHA-256: a1b2c3... ✅                                 │ │
│ │ ● 12/06 14:00 Análisis iniciado — Sistema              │ │
│ │   Progreso: 67%                                         │ │
│ │                                                         │ │
│ │ [Exportar Cadena PDF]                                   │ │
│ └─────────────────────────────────────────────────────────┘ │
│                                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ Análisis Realizados                                     │ │
│ │                                                         │ │
│ │ ┌──────────┬──────────┬────────┬────────┬────────────┐ │ │
│ │ │ Módulo   │ Estado   │ Inicio │ Durac. │ Hallazgos  │ │ │
│ │ ├──────────┼──────────┼────────┼────────┼────────────┤ │ │
│ │ │ Disk Img │ ✅ Comp. │ 09:15  │ 2h 15m │ —          │ │ │
│ │ │ Memory   │ 🔶 En cur│ 14:00  │ —      │ 12 prelim. │ │ │
│ │ │ Network  │ ⏳ Pend. │ —      │ —      │ —          │ │ │
│ │ └──────────┴──────────┴────────┴────────┴────────────┘ │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

### 8.6 Vista de Módulo de Análisis (ej: Memory Forensics)

```
┌─────────────────────────────────────────────────────────────┐
│ ← Volver a FC-2026-0142 > EV-001                            │
│                                                             │
│ 🧠 Memory Forensics — EV-001                                │
│                                                             │
│ [Configuración] [Progreso] [Resultados (47)] [Hallazgos]    │
│ ─────────────────────────────────────────────────────────── │
│                                                             │
│ TAB: CONFIGURACIÓN                                          │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │                                                         │ │
│ │ Evidencia de memoria:                                   │ │
│ │ ┌─────────────────────────────────────────────────┐     │ │
│ │ │ memory_dump_20260612.raw                    ▼  │     │ │
│ │ └─────────────────────────────────────────────────┘     │ │
│ │                                                         │ │
│ │ Plugins a ejecutar:                                     │ │
│ │ ┌─────────────────────────────────────────────────┐     │ │
│ │ │ ☑ pslist     — Lista de procesos                │     │ │
│ │ │ ☑ netscan    — Conexiones de red                │     │ │
│ │ │ ☑ dlllist    — DLLs cargadas                    │     │ │
│ │ │ ☑ hashdump   — Hashes de contraseñas            │     │ │
│ │ │ ☐ filescan   — Archivos en memoria              │     │ │
│ │ │ ☐ malfind    — Código malicioso                 │     │ │
│ │ │ ☐ cmdline    — Líneas de comando                │     │ │
│ │ │ ☐ envars     — Variables de entorno             │     │ │
│ │ └─────────────────────────────────────────────────┘     │ │
│ │                                                         │ │
│ │ Perfil del sistema operativo:                           │ │
│ │ ┌──────────────────────────────┐                        │ │
│ │ │ Win10x64                 ▼  │                        │ │
│ │ └──────────────────────────────┘                        │ │
│ │                                                         │ │
│ │                        [Iniciar Análisis ▶]             │ │
│ └─────────────────────────────────────────────────────────┘ │
│                                                             │
│ TAB: PROGRESO (cuando está en curso)                        │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ Análisis en progreso                                    │ │
│ │ ████████████████░░░░░░░░  67%                           │ │
│ │ Plugin 4 de 6 — netscan — ETA: 3 min 12 seg            │ │
│ │                                                         │ │
│ │ ┌─ Log ─────────────────────────────────────────────┐   │ │
│ │ │ [14:00:01] Iniciando Volatility3...                │   │ │
│ │ │ [14:00:03] Perfil detectado: Win10x64              │   │ │
│ │ │ [14:00:15] pslist: 142 procesos encontrados        │   │ │
│ │ │ [14:01:22] netscan: analizando conexiones...       │   │ │
│ │ │ [14:01:45] █                                       │   │ │
│ │ └────────────────────────────────────────────────────┘   │ │
│ │                                                         │ │
│ │ [Pausar ⏸]  [Cancelar ■]                                │ │
│ └─────────────────────────────────────────────────────────┘ │
│                                                             │
│ TAB: RESULTADOS                                             │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ 🔍 Filtrar hallazgos...    │ Plugin ▼ │ Severidad ▼    │ │
│ │                                                         │ │
│ │ ┌─────┬──────────┬──────────┬──────────┬─────────────┐ │ │
│ │ │  #  │ Plugin   │ Hallazgo │ Sever.   │ Acciones    │ │ │
│ │ ├─────┼──────────┼──────────┼──────────┼─────────────┤ │ │
│ │ │  1  │ netscan  │ Conex.   │ 🔴 Alta  │ [📄][+Inf] │ │ │
│ │ │     │          │ susp.    │          │             │ │ │
│ │ │  2  │ pslist   │ Proc.    │ 🟠 Media │ [📄][+Inf] │ │ │
│ │ │     │          │ oculto   │          │             │ │ │
│ │ │  3  │ dlllist  │ DLL      │ 🟡 Baja  │ [📄][+Inf] │ │ │
│ │ │     │          │ firmada  │          │             │ │ │
│ │ └─────┴──────────┴──────────┴──────────┴─────────────┘ │ │
│ │                                                         │ │
│ │ [Exportar CSV]  [Exportar PDF]  [+ Agregar al informe]  │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘

Acciones por hallazgo:
[📄] = Ver detalle del hallazgo (modal)
[+Inf] = Agregar este hallazgo al informe del caso
```

### 8.7 Constructor de Informes

```
┌─────────────────────────────────────────────────────────────┐
│ ← Volver a FC-2026-0142                                     │
│                                                             │
│ 📄 Informe — FC-2026-0142                    [PDF] [HTML] [💾]│
│                                                             │
│ ┌──────────────────┬──────────────────────────────────────┐ │
│ │ Secciones        │ Vista Previa                         │ │
│ │                  │                                      │ │
│ │ ☑ Portada       │ ┌──────────────────────────────────┐ │ │
│ │ ☑ Resumen       │ │                                  │ │ │
│ │ ☑ Metodología   │ │   INFORME PERICIAL               │ │ │
│ │ ☑ Evidencias    │ │   FC-2026-0142                   │ │ │
│ │ ☑ Hallazgos     │ │   Fraude Bancario Internacional  │ │ │
│ │ ☑ Cadena        │ │                                  │ │ │
│ │   Custodia      │ │   Fecha: 12/06/2026              │ │ │
│ │ ☑ Conclusiones  │ │   Examinador: María García       │ │ │
│ │ ☐ Anexos        │ │                                  │ │ │
│ │                  │ │   ─────────────────────────────  │ │ │
│ │ ─────────────── │ │                                  │ │ │
│ │ Narrativa:      │ │   1. RESUMEN EJECUTIVO           │ │ │
│ │ [Editar texto]  │ │   Se realizó análisis forense    │ │ │
│ │                  │ │   digital al dispositivo...      │ │ │
│ │ ─────────────── │ │                                  │ │ │
│ │ Versiones:      │ │   2. METODOLOGÍA                 │ │ │
│ │ v3 (actual)     │ │   Se utilizaron las siguientes   │ │ │
│ │ v2 (12/06 14h)  │ │   herramientas...                │ │ │
│ │ v1 (12/06 10h)  │ │                                  │ │ │
│ │                  │ │   ...                            │ │ │
│ │                  │ │                                  │ │ │
│ │                  │ └──────────────────────────────────┘ │ │
│ └──────────────────┴──────────────────────────────────────┘ │
│                                                             │
│ [Generar PDF]  [Generar HTML]  [Guardar borrador]           │
└─────────────────────────────────────────────────────────────┘

Panel izquierdo: 280px, bg #0f1320
Panel derecho: fluid, bg #0a0e1a, preview con bg blanco simulado (paper)
  La vista previa simula apariencia del PDF final con fondo claro
  para que el usuario vea cómo se verá impreso
```

### 8.8 Configuración

```
┌─────────────────────────────────────────────────────────────┐
│ Configuración                                               │
│                                                             │
│ [Perfil] [Aplicación] [Herramientas] [Almacenamiento]       │
│ ─────────────────────────────────────────────────────────── │
│                                                             │
│ TAB: PERFIL                                                 │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │                                                         │ │
│ │ ┌──────┐                                               │ │
│ │ │  MG  │  María García                                  │ │
│ │ │  👤  │  Agente Especial — Badge #4521                 │ │
│ │ └──────┘  FBI — Digital Forensics Unit                  │ │
│ │                                                         │ │
│ │ Nombre completo:                                        │ │
│ │ ┌─────────────────────────────────────────────────┐     │ │
│ │ │ María García Rodríguez                          │     │ │
│ │ └─────────────────────────────────────────────────┘     │ │
│ │                                                         │ │
│ │ Número de badge:                                        │ │
│ │ ┌──────────────────────────────┐                        │ │
│ │ │ 4521                         │                        │ │
│ │ └──────────────────────────────┘                        │ │
│ │                                                         │ │
│ │ Agencia:                                                │ │
│ │ ┌─────────────────────────────────────────────────┐     │ │
│ │ │ Federal Bureau of Investigation             ▼  │     │ │
│ │ └─────────────────────────────────────────────────┘     │ │
│ │                                                         │ │
│ │                              [Guardar cambios]          │ │
│ └─────────────────────────────────────────────────────────┘ │
│                                                             │
│ TAB: HERRAMIENTAS                                           │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ Rutas de herramientas externas                          │ │
│ │                                                         │ │
│ │ dd:                                                     │ │
│ │ ┌──────────────────────────────────────┐ ┌──────────┐  │ │
│ │ │ C:\tools\gnuwin32\bin\dd.exe        │ │ [Test] ✅│  │ │
│ │ └──────────────────────────────────────┘ └──────────┘  │ │
│ │                                                         │ │
│ │ Volatility3:                                            │ │
│ │ ┌──────────────────────────────────────┐ ┌──────────┐  │ │
│ │ │ C:\tools\volatility3\vol.exe        │ │ [Test] ✅│  │ │
│ │ └──────────────────────────────────────┘ └──────────┘  │ │
│ │                                                         │ │
│ │ ADB:                                                    │ │
│ │ ┌──────────────────────────────────────┐ ┌──────────┐  │ │
│ │ │ C:\tools\platform-tools\adb.exe     │ │ [Test] ❌│  │ │
│ │ └──────────────────────────────────────┘ └──────────┘  │ │
│ │ ⚠️ ADB no responde. Verifique la ruta.                  │ │
│ │                                                         │ │
│ │ Wireshark/tshark:                                       │ │
│ │ ┌──────────────────────────────────────┐ ┌──────────┐  │ │
│ │ │ C:\Program Files\Wireshark\tshark..│ │ [Test] ✅│  │ │
│ │ └──────────────────────────────────────┘ └──────────┘  │ │
│ └─────────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────────┘
```

---

## 9. Animaciones y Transiciones

| Elemento | Propiedad | Duración | Easing |
|---|---|---|---|
| Hover en botones/cards | background, border-color | 150ms | ease |
| Modal entrada | opacity, transform (scale) | 200ms | ease-out |
| Modal salida | opacity, transform (scale) | 150ms | ease-in |
| Dropdown open | opacity, transform (translateY) | 150ms | ease-out |
| Toast entrada | transform (translateX) | 200ms | ease-out |
| Toast salida | transform (translateX), opacity | 150ms | ease-in |
| Tab content | opacity | 150ms | ease |
| Sidebar collapse | width | 200ms | ease |
| Progress bar fill | width | 300ms | ease |
| Skeleton shimmer | background-position | 1500ms | linear (infinite) |
| Expand/collapse rows | height, opacity | 200ms | ease |

---

## 10. Sombras y Elevation

| Nivel | Sombra | Uso |
|---|---|---|
| 0 | none | Elementos en reposo (tabla, texto) |
| 1 | `0 1px 3px rgba(0,0,0,0.3)` | Cards en reposo |
| 2 | `0 4px 12px rgba(0,0,0,0.4)` | Cards en hover, dropdowns |
| 3 | `0 8px 24px rgba(0,0,0,0.5)` | Modales, popovers |
| 4 | `0 20px 60px rgba(0,0,0,0.6)` | Modales grandes, diálogos críticos |

---

## 11. Border Radius

| Token | Valor | Uso |
|---|---|---|
| `--radius-sm` | 4px | Badges, inputs sm, tags |
| `--radius-md` | 6px | Botones, inputs, sidebar items |
| `--radius-lg` | 8px | Cards, tablas |
| `--radius-xl` | 12px | Modales, diálogos |
| `--radius-full` | 9999px | Pills, avatares circulares |

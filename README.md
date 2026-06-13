<div align="center">

```
███████╗ ██████╗ ██████╗ ███████╗ ██████╗ █████╗ ████████╗ █████╗ ██████╗  █████╗ ████████╗██████╗ 
██╔════╝██╔═══██╗██╔══██╗██╔════╝██╔════╝██╔══██╗╚══██╔══╝██╔══██╗██╔══██╗██╔══██╗╚══██╔══╝██╔══██╗
█████╗  ██║   ██║██║  ██║█████╗  ██║     ███████║   ██║   ███████║██████╔╝███████║   ██║   ██████╔╝
██╔══╝  ██║   ██║██║  ██║██╔══╝  ██║     ██╔══██║   ██║   ██╔══██║██╔══██╗██╔══██║   ██║   ██╔══██╗
██║     ╚██████╔╝██████╔╝███████╗╚██████╗██║  ██║   ██║   ██║  ██║██║  ██║██║  ██║   ██║   ██║  ██║
╚═╝      ╚═════╝ ╚═════╝ ╚══════╝ ╚═════╝╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝   ╚═╝  ╚═╝
```

### `[ DIGITAL FORENSICS PLATFORM // FBI // GUARDIA CIVIL ]`

```
    ╔══════════════════════════════════════════════════════════════════════╗
    ║  [ SYSTEM STATUS: OPERATIONAL ]  [ THREAT LEVEL: MAXIMUM ]         ║
    ║  [ CLEARANCE: TOP SECRET ]       [ PROTOCOL: ACTIVE ]              ║
    ╚══════════════════════════════════════════════════════════════════════╝
```

<p align="center">
  <img src="https://img.shields.io/badge/STATUS-OPERATIONAL-00f0ff?style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIyNCIgaGVpZ2h0PSIyNCIgdmlld0JveD0iMCAwIDI0IDI0IiBmaWxsPSJub25lIiBzdHJva2U9IiMwMGYwZmYiIHN0cm9rZS13aWR0aD0iMiIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIj48cGF0aCBkPSJNMTIgMjdzLTYtOS02LTEwYTYgNiAwIDAgMSAxMiAwYzAgMS02IDEwLTYgMTBaIi8+PC9zdmc+&logoColor=00f0ff" alt="Status">
  <img src="https://img.shields.io/badge/VERSION-0.2.0-ff00ff?style=for-the-badge&logo=semver&logoColor=ff00ff" alt="Version">
  <img src="https://img.shields.io/badge/RUST-2021-ff6600?style=for-the-badge&logo=rust&logoColor=ff6600" alt="Rust">
  <img src="https://img.shields.io/badge/REACT-18-00f0ff?style=for-the-badge&logo=react&logoColor=00f0ff" alt="React">
  <img src="https://img.shields.io/badge/TAURI-2.0-39ff14?style=for-the-badge&logo=tauri&logoColor=39ff14" alt="Tauri">
  <img src="https://img.shields.io/badge/TECHNIQUES-63+-ff00ff?style=for-the-badge&logo=hackthebox&logoColor=ff00ff" alt="Techniques">
</p>

<p align="center">
  <img src="https://img.shields.io/badge/ISO-27037-00f0ff?style=flat-square" alt="ISO 27037">
  <img src="https://img.shields.io/badge/ISO-27042-00f0ff?style=flat-square" alt="ISO 27042">
  <img src="https://img.shields.io/badge/NIST-SP800--86-ff00ff?style=flat-square" alt="NIST">
  <img src="https://img.shields.io/badge/SWGDE-COMPLIANT-39ff14?style=flat-square" alt="SWGDE">
  <img src="https://img.shields.io/badge/RFCE-ADMISSIBLE-ff6600?style=flat-square" alt="RFCE">
</p>

---

### `[ MISSION BRIEFING ]`

</div>

**ForensatorAAP** es una plataforma de **forense digital de nivel operativo** diseñada para agencias de aplicación de la ley (FBI, Guardia Civil, INTERPOL). Combina un motor forense híbrido (open-source + parsers propietarios en Rust) con una interfaz gráfica profesional para la adquisición, análisis y generación de informes de evidencia digital.

> *"La evidencia digital no miente. Solo necesita quien sepa escucharla."*

---

## `[ TABLE OF CONTENTS ]`

```
    ╔══════════════════════════════════════════════════════════════════════╗
    ║  01. ARQUITECTURA          05. CONFIGURACIÓN                        ║
    ║  02. CAPACIDADES           06. USO                                  ║
    ║  03. INSTALACIÓN           07. TÉCNICAS FORENSES                    ║
    ║  04. REQUISITOS            08. ROADMAP                              ║
    ╚══════════════════════════════════════════════════════════════════════╝
```

---

## `[ 01 ]` ARQUITECTURA DEL SISTEMA

```mermaid
graph TB
    subgraph FRONTEND["🖥️ FRONTEND // React + TypeScript + Tailwind"]
        direction TB
        UI[Interfaz Gráfica]
        USB[🔌 Detección USB]
        DI[💿 Disk Imaging]
        SK[🔍 SleuthKit Analysis]
        ET[🛠️ 63 Técnicas]
        DB[📊 Dashboard]
        RP[📄 Reports]
    end

    subgraph BACKEND["⚙️ BACKEND // Rust + Tauri 2"]
        direction TB
        TAURI[Tauri Runtime]
        SEC[🔐 Security Layer]
        CUST[⛓️ Cadena Custodia]
        
        subgraph ENGINES["🔧 MOTOR FORENSE"]
            direction LR
            DISK[Disk Engine]
            MEM[Memory Engine]
            MOB[Mobile Engine]
            NET[Network Engine]
            FW[Firmware Engine]
            OS[OS Artifacts]
            BRW[Browser Engine]
            ENC[Encryption]
            AF[Anti-Forensics]
        end
    end

    subgraph STORAGE["💾 STORAGE"]
        direction TB
        SQLite[(SQLite)]
        EV[(Evidence/)]
        RP2[(Reports/)]
        TMP[(Temp/)]
    end

    subgraph TOOLS["🔨 HERRAMIENTAS EXTERNAS"]
        direction LR
        DD[dd/dc3dd]
        VOL[Volatility 3]
        TSK[SleuthKit]
        TSH[tshark]
        ADB[ADB]
        BIN[binwalk]
        PR[PhotoRec]
    end

    UI --> TAURI
    USB --> SEC
    DI --> SEC
    SK --> SEC
    ET --> SEC
    SEC --> CUST
    CUST --> ENGINES
    ENGINES --> TOOLS
    ENGINES --> STORAGE
    TAURI --> STORAGE
```

---

## `[ 02 ]` MAPA DE CAPACIDADES

```mermaid
mindmap
  root((ForensatorAAP))
    💿 DISK & FILESYSTEM
      dd / dc3dd / AFF4
      SleuthKit completo
      PhotoRec carving
      NTFS / APFS / ext4
      Deleted files recovery
      Timeline generation
    🧠 MEMORY FORENSICS
      Volatility 3 plugins
      LiME acquisition
      WinPMem acquisition
      Process injection
      Rootkit detection
      Network connections
    📱 MOBILE
      Android ADB
      iOS libimobiledevice
      WhatsApp extraction
      Signal extraction
      Chrome/Firefox data
      Geolocation EXIF
    🌐 NETWORK
      tshark PCAP
      DNS analysis
      HTTP reconstruction
      SSL/TLS analysis
      Network timeline
      Anomaly detection
    🔧 FIRMWARE / IoT
      binwalk analysis
      Strings extraction
      Credentials search
      Backdoor detection
      Filesystem extraction
    🖥️ OS ARTIFACTS
      Windows Registry
      Prefetch / ShimCache
      EVTX Event Logs
      LNK / Jump Lists
      Shellbags
      bash_history
      systemd journal
    🌍 BROWSER & CLOUD
      Chrome History
      Firefox places.sqlite
      Cookies extraction
      Saved passwords
      Bookmarks
      Cloud cache
    🔐 ENCRYPTION
      BitLocker detection
      FileVault detection
      LUKS detection
      VeraCrypt detection
    👻 ANTI-FORENSICS
      Timestomping
      ADS detection
      File slack
      Steganography
      Data wiping
      Log clearing
```

---

## `[ 03 ]` INSTALACIÓN

### `[ 3.1 ]` REQUISITOS PREVIOS

<div align="center">

| Componente | Versión Mínima | Recomendado | Obligatorio |
|:----------:|:--------------:|:-----------:|:-----------:|
| **OS** | Windows 10 / Ubuntu 20.04 / macOS 12 | Windows 11 / Ubuntu 22.04 | Sí |
| **RAM** | 8 GB | 16 GB+ | Sí |
| **Disco** | 100 GB libre | 500 GB+ SSD | Sí |
| **Rust** | 1.70+ | 1.75+ | Sí |
| **Node.js** | 18 LTS | 20 LTS | Sí |
| **USB** | 3.0 | 3.1+ | Recomendado |

</div>

### `[ 3.2 ]` INSTALACIÓN EN WINDOWS

```powershell
# ╔══════════════════════════════════════════════════════════╗
# ║  PASO 1: Clonar repositorio                             ║
# ╚══════════════════════════════════════════════════════════╝
git clone https://github.com/murdok1982/ForensatorAAP.git
cd ForensatorAAP

# ╔══════════════════════════════════════════════════════════╗
# ║  PASO 2: Ejecutar script de instalación automática      ║
# ╚══════════════════════════════════════════════════════════╝
.\scripts\setup.ps1

# Esto instalará:
# ✓ Rust toolchain
# ✓ Node.js 20 LTS
# ✓ Tauri CLI
# ✓ SleuthKit, dc3dd, AFF4, PhotoRec, TestDisk
# ✓ Wireshark (tshark)
# ✓ binwalk
# ✓ ADB (Android Debug Bridge)
# ✓ Volatility 3
# ✓ python-evtx
# ✓ WinPMem
```

### `[ 3.3 ]` INSTALACIÓN EN LINUX

```bash
# ╔══════════════════════════════════════════════════════════╗
# ║  PASO 1: Clonar repositorio                             ║
# ╚══════════════════════════════════════════════════════════╝
git clone https://github.com/murdok1982/ForensatorAAP.git
cd ForensatorAAP

# ╔══════════════════════════════════════════════════════════╗
# ║  PASO 2: Ejecutar script de instalación automática      ║
# ╚══════════════════════════════════════════════════════════╝
chmod +x scripts/setup.sh
sudo ./scripts/setup.sh

# ╔══════════════════════════════════════════════════════════╗
# ║  PASO 3: Instalar dependencias frontend                 ║
# ╚══════════════════════════════════════════════════════════╝
npm install

# ╔══════════════════════════════════════════════════════════╗
# ║  PASO 4: Verificar herramientas forenses                ║
# ╚══════════════════════════════════════════════════════════╝
chmod +x scripts/verify-forensic-tools.sh
./scripts/verify-forensic-tools.sh
```

### `[ 3.4 ]` INSTALACIÓN CON DOCKER

```bash
# ╔══════════════════════════════════════════════════════════╗
# ║  Entorno de desarrollo completo con todas las tools     ║
# ╚══════════════════════════════════════════════════════════╝
docker-compose -f docker-compose.dev.yml up -d

# Acceder al contenedor
docker exec -it forensator-dev bash

# Verificar herramientas
./scripts/verify-forensic-tools.sh
```

### `[ 3.5 ]` VERIFICACIÓN DE INSTALACIÓN

```
╔══════════════════════════════════════════════════════════════════════╗
║                    VERIFICACIÓN DE HERRAMIENTAS                      ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  ✓ SleuthKit ............. [mmls v4.11.1]                           ║
║  ✓ dc3dd ................. [v7.3.1]                                 ║
║  ✓ AFF4 .................. [affcat v20220105]                       ║
║  ✓ PhotoRec .............. [v7.1]                                   ║
║  ✓ tshark ................ [v4.0.6]                                 ║
║  ✓ binwalk ............... [v2.3.3]                                 ║
║  ✓ ADB ................... [v34.0.4]                                ║
║  ✓ libimobiledevice ...... [v1.3.0]                                 ║
║  ✓ Volatility 3 .......... [v3.0.1]                                 ║
║  ✓ hivex ................. [v1.3.23]                                ║
║  ✓ python-evtx ........... [v0.8.0]                                 ║
║                                                                      ║
║  [ STATUS: ALL TOOLS OPERATIONAL ]                                   ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

---

## `[ 04 ]` CONFIGURACIÓN

### `[ 4.1 ]` ESTRUCTURA DE DIRECTORIOS

```
ForensatorAAP/
├── evidence/                    ← EVIDENCIA DIGITAL
│   ├── inbox/                   ← Recién recibida (sin procesar)
│   ├── active/                  ← En análisis activo
│   ├── archived/                ← Casos cerrados
│   └── quarantine/              ← Sospechosa/maliciosa
│
├── reports/                     ← INFORMES FORENSES
│   ├── templates/               ← Plantillas HTML/PDF
│   ├── drafts/                  ← En progreso
│   ├── final/                   ← Finalizados
│   └── output/                  ← PDFs, HTMLs generados
│
├── temp/                        ← ARCHIVOS TEMPORALES
│   ├── imaging/                 ← Imágenes temporales
│   ├── extraction/              ← Datos extraídos
│   └── analysis/                ← Análisis en curso
│
├── config/                      ← CONFIGURACIÓN
│   └── tools.json               ← Rutas a herramientas externas
│
├── logs/                        ← LOGS DEL SISTEMA
│   ├── app.log                  ← Log de aplicación
│   ├── forensic.log             ← Log forense
│   └── audit.log                ← Log de auditoría
│
└── src-tauri/                   ← BACKEND RUST
    └── migrations/              ← Migraciones SQLite
```

### `[ 4.2 ]` CONFIGURACIÓN DE HERRAMIENTAS

Edita `config/tools.json` para ajustar las rutas:

```json
{
  "disk_imaging": {
    "dd": "/bin/dd",
    "dc3dd": "/usr/bin/dc3dd",
    "affcopy": "/usr/bin/affcopy"
  },
  "sleuthkit": {
    "mmls": "/usr/bin/mmls",
    "fsstat": "/usr/bin/fsstat",
    "fls": "/usr/bin/fls",
    "istat": "/usr/bin/istat",
    "icat": "/usr/bin/icat"
  },
  "memory": {
    "volatility3": "/usr/local/bin/vol",
    "winpmem": "C:\\Tools\\winpmem.exe"
  },
  "mobile": {
    "adb": "/usr/bin/adb",
    "idevice_id": "/usr/bin/idevice_id"
  }
}
```

### `[ 4.3 ]` COMPILAR Y EJECUTAR

```bash
# ╔══════════════════════════════════════════════════════════╗
# ║  Modo desarrollo (hot-reload)                           ║
# ╚══════════════════════════════════════════════════════════╝
npx tauri dev

# ╔══════════════════════════════════════════════════════════╗
# ║  Modo producción (binario optimizado)                    ║
# ╚══════════════════════════════════════════════════════════╝
npx tauri build

# El binario se genera en:
# Windows: src-tauri/target/release/forensator-aap.exe
# Linux:   src-tauri/target/release/forensator-aap
# macOS:   src-tauri/target/release/forensator-aap
```

---

## `[ 05 ]` USO

### `[ 5.1 ]` PRIMER ACCESO

```
╔══════════════════════════════════════════════════════════════════════╗
║                                                                      ║
║   ██████╗  ██████╗ ███╗   ██╗███████╗████████╗                      ║
║   ██╔══██╗██╔═══██╗████╗  ██║██╔════╝╚══██╔══╝                     ║
║   ██████╔╝██║   ██║██╔██╗ ██║█████╗     ██║                         ║
║   ██╔═══╝ ██║   ██║██║╚██╗██║██╔══╝     ██║                         ║
║   ██║     ╚██████╔╝██║ ╚████║███████╗   ██║                         ║
║   ╚═╝      ╚═════╝ ╚═╝  ╚═══╝╚══════╝   ╚═╝                         ║
║                                                                      ║
║   [ CREDENCIALES POR DEFECTO ]                                       ║
║                                                                      ║
║   Usuario:    admin                                                  ║
║   Contraseña: admin123                                               ║
║                                                                      ║
║   ⚠️  CAMBIAR CONTRASEÑA EN PRIMER ACCESO                            ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

### `[ 5.2 ]` FLUJO DE TRABAJO FORENSE

```mermaid
graph LR
    A[🔌 Conectar<br/>Dispositivo] --> B[🔍 Detectar<br/>USB]
    B --> C[💿 Adquirir<br/>Imagen]
    C --> D[✅ Verificar<br/>Hashes]
    D --> E[🛠️ Analizar<br/>Evidencia]
    E --> F[📊 Revisar<br/>Hallazgos]
    F --> G[📄 Generar<br/>Informe]
    G --> H[⚖️ Presentar<br/>en Corte]
    
    style A fill:#0a0e1a,stroke:#00f0ff,color:#00f0ff
    style B fill:#0a0e1a,stroke:#00f0ff,color:#00f0ff
    style C fill:#0a0e1a,stroke:#ff00ff,color:#ff00ff
    style D fill:#0a0e1a,stroke:#ff00ff,color:#ff00ff
    style E fill:#0a0e1a,stroke:#39ff14,color:#39ff14
    style F fill:#0a0e1a,stroke:#39ff14,color:#39ff14
    style G fill:#0a0e1a,stroke:#ff6600,color:#ff6600
    style H fill:#0a0e1a,stroke:#ff6600,color:#ff6600
```

### `[ 5.3 ]` FLUJO DETALLADO PASO A PASO

#### PASO 1: CREAR CASO FORENSE

```
┌─────────────────────────────────────────────────────────────────┐
│  [ NUEVO CASO FORENSE ]                                         │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Número de caso:  GC-2026-0042                                   │
│  Título:          Análisis dispositivo móvil - Operación Tritón  │
│  Descripción:     Extracción y análisis de datos de terminal     │
│                   Android incautado en operación contra red de   │
│                   distribución.                                  │
│  Prioridad:       [●] CRÍTICA                                    │
│                                                                  │
│  Examinador:      Agente García // GC-2847 // UTECO              │
│  Fecha:           2026-06-13T09:00:00Z                           │
│                                                                  │
│  [ CREAR CASO ]                                                  │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

#### PASO 2: DETECTAR Y ADQUIRIR EVIDENCIA

```
┌─────────────────────────────────────────────────────────────────┐
│  [ DETECCIÓN USB ]                                              │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Dispositivos detectados:                                       │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ 📱 Samsung Galaxy S24                                    │   │
│  │    Tipo: Mobile (Android)                                │   │
│  │    Serial: R5CR30ABCDE                                   │   │
│  │    Capacidad: 128 GB                                     │   │
│  │    Estado: Conectado                                     │   │
│  │    [ ANALIZAR ]  [ ADQUIRIR ]                            │   │
│  └──────────────────────────────────────────────────────────┘   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │ 💾 Kingston DataTraveler 64GB                            │   │
│  │    Tipo: Mass Storage                                    │   │
│  │    Serial: 0x1A2B3C4D                                    │   │
│  │    Capacidad: 64 GB                                      │   │
│  │    Device: /dev/sdb                                      │   │
│  │    [ ANALIZAR ]  [ ADQUIRIR ]                            │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  Última actualización: hace 2 segundos                          │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

#### PASO 3: DISK IMAGING CON VERIFICACIÓN

```
┌─────────────────────────────────────────────────────────────────┐
│  [ DISK IMAGING ]                                               │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Origen:      /dev/sdb                                          │
│  Destino:     /evidence/active/GC-2026-0042/E001.E01            │
│  Formato:     E01 (Expert Witness)                               │
│                                                                  │
│  ████████████████████████████████████░░░░░░░░░  78%              │
│                                                                  │
│  Velocidad:     245 MB/s                                        │
│  Procesado:     48.2 GB / 61.8 GB                               │
│  Tiempo restante: 55 segundos                                    │
│                                                                  │
│  [ LOG EN TIEMPO REAL ]                                          │
│  > Iniciando adquisición...                                      │
│  > Calculando hashes SHA-256 + MD5...                            │
│  > Formato: E01 con compresión                                   │
│  > Progreso: 78% completado                                      │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

#### PASO 4: ANÁLISIS CON TÉCNICAS FORENSES

```
┌─────────────────────────────────────────────────────────────────┐
│  [ TÉCNICAS DE EXTRACCIÓN ]                                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ▼ DISK & FILE SYSTEM                                           │
│    ☑ SleuthKit Analysis                                          │
│    ☑ PhotoRec File Carving                                       │
│    ☑ Deleted Files Recovery                                      │
│                                                                  │
│  ▼ MOBILE FORENSICS                                             │
│    ☑ WhatsApp Extraction (msgstore.db)                           │
│    ☑ Chrome History & Cookies                                    │
│    ☑ Geolocation Data                                            │
│                                                                  │
│  ▼ ANTI-FORENSICS DETECTION                                     │
│    ☑ Timestomping Detection                                      │
│    ☑ Data Hiding (ADS)                                           │
│                                                                  │
│  [ EJECUTAR ANÁLISIS SELECCIONADO (7 técnicas) ]                │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

#### PASO 5: GENERAR INFORME DE INTELIGENCIA

```
┌─────────────────────────────────────────────────────────────────┐
│  [ INFORME DE INTELIGENCIA ]                                    │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Caso:         GC-2026-0042                                      │
│  Tipo:         [●] Dual (Técnico + Ejecutivo)                    │
│                                                                  │
│  Secciones incluidas:                                            │
│    ✓ Resumen ejecutivo                                           │
│    ✓ Cadena de custodia verificable                              │
│    ✓ Hallazgos técnicos con IOCs                                 │
│    ✓ Timeline de eventos                                         │
│    ✓ Evidencias con hashes SHA-256                               │
│    ✓ Conclusiones y recomendaciones                              │
│                                                                  │
│  [ GENERAR INFORME ]                                             │
│                                                                  │
│  Informes generados:                                             │
│  📄 Informe_Tecnico_GC-2026-0042.pdf         [ PREVIEW ] [ PDF ] │
│  📄 Informe_Ejecutivo_GC-2026-0042.html      [ PREVIEW ] [ PDF ] │
│                                                                  │
│  Hash del informe:                                               │
│  SHA-256: a1b2c3d4e5f6...                                       │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

---

## `[ 06 ]` TÉCNICAS FORENSES IMPLEMENTADAS

<div align="center">

```
╔══════════════════════════════════════════════════════════════════════╗
║                                                                      ║
║                    63 TÉCNICAS FORENSES OPERATIVAS                   ║
║                                                                      ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║   💿 DISK (6)      🧠 MEMORY (6)     📱 MOBILE (8)                  ║
║   🌐 NETWORK (4)   🔧 FIRMWARE (3)   🖥️ OS (15)                     ║
║   🌍 BROWSER (8)   📧 EMAIL (2)      🔐 ENCRYPTION (4)              ║
║   👻 ANTI-FORENSICS (7)                                              ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

</div>

<details>
<summary><b>[ VER LISTA COMPLETA DE 63 TÉCNICAS ]</b></summary>

### 💿 DISK & FILE SYSTEM (6)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Raw Imaging | `dd` | Adquisición bit-a-bit sin modificación |
| Hash Imaging | `dc3dd` | Imaging con hashlog integrado |
| AFF4 Format | `affcopy` | Advanced Forensic Format con compresión |
| Filesystem Analysis | `SleuthKit` | mmls, fsstat, fls, istat, icat |
| File Carving | `PhotoRec` | Recuperación por signatures |
| Partition Recovery | `TestDisk` | Recuperación de particiones perdidas |

### 🧠 MEMORY FORENSICS (6)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Process List | `Volatility 3 pslist` | Lista de procesos en memoria |
| Network Connections | `Volatility 3 netscan` | Conexiones de red activas |
| DLL Analysis | `Volatility 3 dlllist` | DLLs cargadas por proceso |
| Injection Detection | `Volatility 3 malfind` | Detección de inyección de código |
| Rootkit Detection | `Volatility 3 ssdt/hooks` | Detección de rootkits |
| Memory Acquisition | `LiME / WinPMem` | Adquisición de RAM |

### 📱 MOBILE (8)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Android Logical | `ADB` | Extracción lógica de Android |
| iOS Extraction | `libimobiledevice` | Extracción de dispositivos iOS |
| WhatsApp | SQLite Parser | msgstore.db, ChatStorage.sqlite |
| Signal | SQLite Parser | signal.db |
| Chrome Mobile | SQLite Parser | History, Cookies, Login Data |
| Firefox Mobile | SQLite Parser | places.sqlite, cookies.sqlite |
| Geolocation | EXIF Parser | GPS de fotos, Google Maps cache |
| App Artifacts | Multi-parser | Datos de aplicaciones |

### 🌐 NETWORK (4)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| PCAP Analysis | `tshark` | Análisis completo de capturas |
| DNS Analysis | `tshark -z dns` | Consultas DNS extraídas |
| HTTP Reconstruction | `tshark -z http` | Transacciones HTTP |
| Anomaly Detection | Custom Parser | Puertos sospechosos, Tor, C2 |

### 🔧 FIRMWARE/IoT (3)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Firmware Analysis | `binwalk` | Extracción de filesystems |
| Strings Extraction | `strings` | Cadenas de texto del firmware |
| Credentials Search | Regex Parser | Búsqueda de credenciales |

### 🖥️ OS ARTIFACTS (15)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Windows Registry | `hivexregedit` | SAM, SYSTEM, SOFTWARE, NTUSER |
| Prefetch Files | Custom Parser | Análisis de ejecución |
| Event Logs | `evtxdump` | EVTX Windows Event Logs |
| LNK Files | Custom Parser | Accesos directos |
| Shellbags | Custom Parser | Historial de carpetas |
| USB History | Registry | USBStor registry key |
| Jump Lists | Custom Parser | listas de saltos |
| Linux syslog | Log Parser | syslog, auth.log, kern.log |
| bash_history | File Parser | Historial de comandos |
| Cron Jobs | File Parser | Tareas programadas |
| systemd journal | `journalctl` | Journal de systemd |
| macOS unified log | `log show` | Unified logging |
| macOS plist | `plist` crate | Preferencias del sistema |
| Safari History | SQLite | Historial de Safari |
| Recent Files | Multi-parser | Archivos recientes |

### 🌍 BROWSER & CLOUD (8)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Chrome History | SQLite Parser | Historial de navegación |
| Chrome Cookies | SQLite Parser | Cookies de sesión |
| Chrome Passwords | DPAPI Decrypt | Contraseñas guardadas |
| Firefox History | SQLite Parser | places.sqlite |
| Firefox Cookies | SQLite Parser | cookies.sqlite |
| Bookmarks | Multi-parser | Marcadores de navegadores |
| Google Drive Cache | File Parser | Cache de Google Drive |
| iCloud Cache | File Parser | Cache de iCloud |

### 📧 EMAIL (2)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| PST/OST | Custom Parser | Outlook emails |
| MBOX | File Parser | Thunderbird, Apple Mail |

### 🔐 ENCRYPTION (4)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| BitLocker | `manage-bde` | Detección y estado |
| FileVault | `fdesetup` | Detección en macOS |
| LUKS | `cryptsetup` | Detección en Linux |
| VeraCrypt | Header Detection | Detección por headers |

### 👻 ANTI-FORENSICS (7)
| Técnica | Herramienta | Descripción |
|---------|-------------|-------------|
| Timestomping | SI vs FN Compare | Comparación de timestamps NTFS |
| ADS Detection | `istat` | Alternate Data Streams |
| File Slack | `blkls` | Análisis de file slack |
| Unallocated Space | `blkls` | Espacio no asignado |
| Steganography | Entropy Analysis | Análisis de entropía |
| Data Wiping | Pattern Detection | Detección de borrado |
| Log Clearing | Gap Analysis | Detección de logs borrados |

</details>

---

## `[ 07 ]` SEGURIDAD

```
╔══════════════════════════════════════════════════════════════════════╗
║                    GATE DE SEGURIDAD CYBERSEC                        ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  ✅ Command Injection ........... BLOQUEADO (tokio::process)          ║
║  ✅ SQL Injection ............... BLOQUEADO (sqlx parametrizado)      ║
║  ✅ Path Traversal .............. BLOQUEADO (validate_evidence_path)  ║
║  ✅ XSS ......................... NO EXISTE (sin dangerouslySet)      ║
║  ✅ Auth Bypass ................. BLOQUEADO (validate_session)        ║
║  ✅ Brute Force ................. BLOQUEADO (rate limiting 5/15min)   ║
║  ✅ System Drive Imaging ........ BLOQUEADO (is_system_drive)         ║
║  ✅ WMIC Injection .............. BLOQUEADO (sanitización quotes)     ║
║                                                                      ║
║  🔐 Autenticación: bcrypt + tokens UUIDv4 + expiración 8h            ║
║  🔐 Cadena de Custodia: SHA-256 encadenado tipo blockchain           ║
║  🔐 Hashes de Evidencia: SHA-256 + MD5 dobles                        ║
║  🔐 CSP estricto: default-src 'self', frame-ancestors 'none'         ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

---

## `[ 08 ]` CUMPLIMIENTO NORMATIVO

```mermaid
graph TB
    subgraph ISO["ISO 27037/27042/27043"]
        I1[Evidencia identificada]
        I2[Evidencia documentada]
        I3[Evidencia preservada]
        I4[Métodos validados]
        I5[Resultados reproducibles]
    end

    subgraph NIST["NIST SP 800-86/101"]
        N1[Integridad preservada]
        N2[Proceso documentado]
        N3[Informes completos]
        N4[Control de acceso]
    end

    subgraph SWGDE["SWGDE"]
        S1[Cadena custodia inmutable]
        S2[Hashes verificables]
        S3[Informes completos]
    end

    subgraph RFCE["RFCE / Federal Rules"]
        R1[Evidencia admisible]
        R2[Cadena documentada]
        R3[Autenticación por hashes]
    end

    subgraph FORENSATOR["ForensatorAAP"]
        F1[Hashes SHA-256 + MD5]
        F2[Cadena custodia blockchain]
        F3[Informes técnico + ejecutivo]
        F4[Auth + RBAC + rate limit]
        F5[Read-only SQLite]
        F6[Timestamps RFC 3339]
    end

    F1 --> I1
    F1 --> I2
    F2 --> I3
    F2 --> S1
    F1 --> S2
    F3 --> I4
    F3 --> I5
    F3 --> N3
    F2 --> N1
    F3 --> N2
    F4 --> N4
    F2 --> S3
    F1 --> R1
    F2 --> R2
    F1 --> R3
```

---

## `[ 09 ]` ROADMAP

```
    ╔══════════════════════════════════════════════════════════════════════╗
    ║  v0.1.0  ✅  Plataforma base + gestión de casos + cadena custodia   ║
    ║  v0.2.0  ✅  Motor forense real + 63 técnicas + USB + SleuthKit     ║
    ║  v0.3.0  🔜  SQLCipher + RBAC + secure delete + FIM                 ║
    ║  v0.4.0  🔜  YARA rules + MITRE ATT&CK + malware analysis           ║
    ║  v0.5.0  🔜  Cloud forensics (AWS, Azure, GCP)                      ║
    ║  v1.0.0  🔜  Versión estable para despliegue operativo               ║
    ╚══════════════════════════════════════════════════════════════════════╝
```

---

## `[ 10 ]` EQUIPO DE DESARROLLO

```
    ┌──────────────────────────────────────────────────────────────────┐
    │                    AGENTIC TEAM PIPELINE                         │
    ├──────────────────────────────────────────────────────────────────┤
    │                                                                  │
    │   [🎯 ORQUESTADOR]                                              │
    │        │                                                         │
    │   ┌────┼────────┐                                                │
    │   │    │        │                                                │
    │   ▼    ▼        ▼                                                │
    │  [FE] [BE]   [UX]  ← FASE 1 (PARALELO)                         │
    │   │    │        │                                                │
    │   └────┼────────┘                                                │
    │        ▼                                                         │
    │   [DEVOPS]         ← FASE 2                                      │
    │        ▼                                                         │
    │   [CODE REVIEW]    ← FASE 3                                      │
    │        ▼                                                         │
    │   [CYBERSEC]       ← FASE 4 (GATE FINAL)                        │
    │        ▼                                                         │
    │   ✅ APPROVED                                                     │
    │                                                                  │
    └──────────────────────────────────────────────────────────────────┘
```

---

<div align="center">

```
    ╔══════════════════════════════════════════════════════════════════════╗
    ║                                                                      ║
    ║   [ END OF TRANSMISSION ]                                            ║
    ║                                                                      ║
    ║   "In a world of zeros and ones, the truth is in the evidence."      ║
    ║                                                                      ║
    ║   ForensatorAAP v0.2.0 // Digital Forensics Platform                ║
    ║   Licensed for law enforcement use only                              ║
    ║                                                                      ║
    ║   ███████╗███████╗██████╗  ██████╗                                  ║
    ║   ██╔════╝██╔════╝██╔══██╗██╔═══██╗                                 ║
    ║   █████╗  █████╗  ██████╔╝██║   ██║                                 ║
    ║   ██╔══╝  ██╔══╝  ██╔══██╗██║   ██║                                 ║
    ║   ██║     ███████╗██║  ██║╚██████╔╝                                 ║
    ║   ╚═╝     ╚══════╝╚═╝  ╚═╝ ╚═════╝                                  ║
    ║                                                                      ║
    ╚══════════════════════════════════════════════════════════════════════╝
```

</div>

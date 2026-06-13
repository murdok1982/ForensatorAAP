# Investigacion Forense Digital — Estado del Arte (2023-2026)

> **RESEARCH INTEL — ForensatorAAP**
> Documento compilado: 12 de junio de 2026
> Alcance: Tecnicas, herramientas, fuentes academicas y estandares de informes forenses digitales

---

## Tabla de Contenidos

1. [Tecnicas Forenses de Ultima Generacion](#1-tecnicas-forenses-de-ultima-generacion)
2. [Herramientas Open-Source de Referencia](#2-herramientas-open-source-de-referencia)
3. [Librerias Rust para Forense](#3-librerias-rust-para-forense)
4. [Librerias JavaScript/TypeScript para Visualizacion Forense](#4-librerias-javascripttypescript-para-visualizacion-forense)
5. [Fuentes y Papers Tecnicos](#5-fuentes-y-papers-tecnicos)
6. [Anti-Forens y Contramedidas](#6-anti-forens-y-contramedidas)
7. [Cadena de Custodia Digital — Normativas](#7-cadena-de-custodia-digital--normativas)
8. [Formatos de Informe Forense Estandar](#8-formatos-de-informe-forense-estandar)
9. [Formatos de Intercambio](#9-formatos-de-intercambio)
10. [Recomendaciones para ForensatorAAP](#10-recomendaciones-para-forensatoraap)

---

## 1. Tecnicas Forenses de Ultima Generacion

### 1.1 Disk Imaging y Adquisicion

#### Metodos de Adquisicion Bit-a-Bit

| Metodo | Descripcion | Herramienta |
|--------|-------------|-------------|
| **dd / dcfldd** | Copia sector por sector tradicional | `dd`, `dcfldd` |
| **EWF (Expert Witness Format)** | Formato comprimido con metadatos de evidencia | `ewf-acquire` (libewf) |
| **AFF4 (Advanced Forensic Format v4)** | Formato moderno, contenedor ZIP-based, soporte multi-volumen | `aff4acquire` |
| **Raw (dd) con hash en-linea** | Imagen cruda + hash SHA-256/BLAKE3 simultaneo | `dd` + `sha256sum`, `blazehash` |
| **Live Acquisition** | Adquisicion en sistema encendido (RAM + disco) | `AVML`, `WinPMEM`, `Magnet RAM Capture` |

#### Manejo de Discos Cifrados

| Cifrado | Tecnica de Extraccion | Estado del Arte (2024-2026) |
|---------|----------------------|---------------------------|
| **BitLocker** | Extraccion de claves desde RAM (cold boot), TPM sniffing, recovery key | Autopsy 4.22+ soporta BitLocker nativo; Sleuth Kit 4.13+ con soporte experimental |
| **FileVault 2** | Extraccion de VEK desde memoria, ataque a EFI bootloader | `fvde` tools, extraccion via modo DFU |
| **LUKS** | Dump de master key desde `/proc/kcore` o RAM, ataque a passphrase | `hashcat` mode 14600/29500, `cryptsetup` con `--master-key-file` |
| **VeraCrypt** | Extraccion de header cifrado, brute-force con GPU | `hashcat` mode 13700+, ataques de memoria con `mimikatz` |

**Tecnicas Avanzadas:**
- **TPM Sniffing**: Interceptacion de bus SPI/LPC entre TPM y CPU para extraer claves de sellado (ataque publicado por Google/Intel 2024)
- **Cold Boot Attack**: Enfriamiento de DIMMs con aire comprimido/nitrogeno para preservar datos post-apagon
- **DMA Attack via Thunderbolt/USB4**: Acceso directo a RAM via interfaces PCIe (PCIe TLP injection)
- **Passphrase Extraction from Hibernation File**: Busqueda de claves en `hiberfil.sys` / `/swap`

### 1.2 Memory Forensics

#### Volatility 3 (2024-2026)

- **Version actual**: 2.28.0 (abril 2026)
- **Repositorio**: https://github.com/volatilityfoundation/volatility3
- **Lenguaje**: Python 3.8+
- **Licencia**: VSL (Volatility Software License)

**Capacidades principales:**
- Analisis de dumps de Windows, Linux, macOS
- Deteccion de procesos ocultos (PSList vs PSTree vs PSScan)
- Extraccion de DLLs inyectadas
- Analisis de conexiones de red (netscan, connscan)
- Extraccion de credenciales (hashdump, lsadump)
- Deteccion de hooks en SSDT/IAT
- Analisis de archivos MACE (Malware Attribute Collection and Extraction)

**Plugins de interes para ForensatorAAP:**
```
windows.info          — Identificacion de SO y perfil
windows.pslist        — Lista de procesos
windows.pstree        — Arbol de procesos
windows.malfind       — Deteccion de inyeccion de codigo
windows.netscan       — Conexiones de red
windows.hashdump      — Extraccion de hashes SAM
windows.registry.*    — Analisis de registro desde memoria
windows.filescan      — Escaneo de objetos de archivo
windows.dumpfiles     — Extraccion de archivos de memoria
linux.check_*         — Deteccion de rootkits Linux
mac.check_*           — Deteccion de rootkits macOS
```

#### Deteccion de Rootkits en Memoria

| Tecnica | Descripcion |
|---------|-------------|
| **Cross-view detection** | Comparar listas de procesos del kernel vs recorridos de memoria |
| **DKOM detection** | Detectar manipulacion de listas enlazadas del kernel (EPROCESS) |
| **SSDT hooking detection** | Comparar SSDT cargada vs tabla original en disco |
| **IAT/EAT hooking** | Detectar redirecciones en tablas de importacion/exportacion |
| **Inline hooking** | Buscar instrucciones JMP/CALL sospechosas al inicio de funciones |
| **Timer/DPC analysis** | Detectar timers maliciosos usados por rootkits |
| **Driver IRP hooking** | Comparar dispatch routines de drivers vs valores esperados |

#### Memory Acquisition Tools

| Herramienta | Plataforma | Formato de salida |
|-------------|-----------|-------------------|
| **AVML** | Linux | Lime/RAW (Rust, binary estatico) |
| **WinPMEM** | Windows | RAW/ELF/crash dump |
| **Magnet RAM Capture** | Windows | RAW (.mem) |
| **LiME** | Linux | Lime/padded (modulo de kernel) |
| **MemProcFS** | Windows/Linux | Sistema de archivos virtual (FUSE) |
| **DAMM** | Cross-platform | Framework de analisis |

### 1.3 Mobile Forensics

#### Android

| Metodo | Nivel de Acceso | Herramientas |
|--------|----------------|--------------|
| **ADB Backup** | Logico (usuario) | `adb backup`, `abe` (Android Backup Extractor) |
| **ADB Pull** | Logico (con debug) | `adb pull /data/` |
| **Fastboot/Bootloader** | Fisico parcial | `fastboot boot recovery.img` |
| **EDL (Emergency Download Mode)** | Fisico completo (Qualcomm) | `edl`, `QFIL`, `qpst` |
| **Chip-off** | Fisico destructivo | Programador SPI/NAND, `binwalk` |
| **ISP (In-System Programming)** | Fisico no destructivo | Pines eMMC/UFS, herramientas ISP |
| **MEID/IMEI bypass** | Variable | `edl` con firehose programmers |

**Artefactos clave de Android:**
- `/data/data/*/databases/` — Bases de datos de aplicaciones (SQLite)
- `/data/misc/wifi/` — Configuracion WiFi, contraseñas
- `/data/system/` — Lock patterns, accounts
- `/data/media/` — Almacenamiento interno
- `apps.db`, `contacts2.db`, `msgstore.db` (WhatsApp)
- WAL (Write-Ahead Logging) files para recuperacion de datos borrados

#### iOS

| Metodo | Nivel | Herramientas |
|--------|-------|--------------|
| **iTunes Backup (cifrado/descifrado)** | Logico | `libimobiledevice`, `idevicebackup2`, `iPhone Backup Extractor` |
| **checkm8 exploit** | Fisico (bootrom, sin parche) | `checkra1n`, `ipwndfu`, `FutureRestore` |
| **libimobiledevice** | Logico/protocolo | Suite completa de herramientas cross-platform |
| **GrayKey / Cellebrite** | Comercial (law enforcement) | Soluciones propietarias |
| **JTAG/ISP para NAND** | Fisico destructivo | Hardware especializado |

**libimobiledevice** (https://github.com/libimobiledevice):
- `ideviceinfo` — Informacion del dispositivo
- `idevicebackup2` — Backup y restaura
- `ifuse` — Montar filesystem via FUSE
- `idevicediagnostics` — Diagnosticos
- `idevicerestore` — Restaurar firmware
- `irecovery` — Comunicacion con iBoot/iBSS
- Soporta hasta iOS 17+ (actualizacion continua 2025-2026)

**Artefactos clave de iOS:**
- `Manifest.db` — Base de datos de archivos del backup
- `sms.db`, `chat.db` — Mensajes
- `CallHistory.storedata` — Historial de llamadas
- `Keychain` — Credenciales (requiere passcode o exploit)
- `Health.sqlite` — Datos de salud
- Unified Logs (`logarchive`) — Logs del sistema

### 1.4 Network Forensics

#### Analisis de PCAP

| Herramienta | Funcion |
|-------------|---------|
| **Wireshark / TShark** | Análisis interactivo y por linea de comandos, 900+ protocolos |
| **Zeek (ex-Bro)** | IDS/analisis de red pasivo, genera logs estructurados |
| **Suricata** | IDS/IPS/NSM, deteccion basada en reglas y machine learning |
| **NetworkMiner** | Extraccion pasiva de archivos, sesiones, credenciales |
| **ChopShop** | Framework de analisis basado en Python |
| **Xplico** | Recuperacion de datos de trafico de red |

#### Deteccion de Anomalias

- **Análisis de flujos (flow analysis)**: `argus`, `nfdump`, `SiLK`
- **Deteccion de beaconing**: Analisis de periodicidad en conexiones C2
- **JA3/JA3S fingerprinting**: Huellas digitales de TLS client/server
- **HASSH**: Fingerprinting de clientes SSH
- **Entropy analysis**: Deteccion de trafico cifrado/exfiltrado por entropia
- **Protocol anomaly detection**: Desviaciones del comportamiento esperado de protocolos

#### Correlacion de Eventos

- **STIX/TAXII**: Estandar OASIS para intercambio de threat intelligence
- **Sigma rules**: Reglas de deteccion genericas para SIEM
- **MITRE ATT&CK mapping**: Correlacion de eventos con tacticas/tecnicas
- **Timeline correlation**: Unificar eventos de red, host y memoria en linea temporal

### 1.5 IoT / Firmware Forensics

#### Extraccion de Firmware

| Metodo | Descripcion | Herramientas |
|--------|-------------|--------------|
| **Dump via UART** | Lectura directa de flash via serial | `flashrom`, `buspirate`, adaptadores USB-UART |
| **JTAG** | Acceso a registros y memoria via Joint Test Action Group | `OpenOCD`, `J-Link`, `FT2232H` |
| **SPI Flash Dump** | Lectura directa del chip SPI | `flashrom`, `CH341A`, `SVOD4` |
| **eMMC/NAND ISP** | Lectura in-system de almacenamiento | `ISP clips`, `MedusaBox` |
| **Firmware update extraction** | Extraer de actualizaciones OTA/publicas | `binwalk`, `firmware-mod-kit` |
| **Chip-off** | Desoldar chip y leer directamente | Programador NAND/SPI, `NAND Xplorer` |

#### Analisis de Firmware

| Herramienta | Funcion |
|-------------|---------|
| **binwalk** | Analisis y extraccion de firmware embebido |
| **Firmware Analysis and Comparison Tool (FACT)** | Analisis automatizado de seguridad de firmware |
| **EMBA** | Embedded Analyzer (análisis de seguridad de firmware Linux) |
| **Ghidra** | Ingenieria inversa de binarios (NSA, open source) |
| **radare2 / rizin** | Framework de ingenieria inversa multiplataforma |
| **QEMU** | Emulacion de firmware para analisis dinamico |

**Dispositivos especificos:**
- **Smartwatches**: Wear OS (ADB), watchOS (backup cifrado), RTOS (JTAG/SWD)
- **Routers**: OpenWrt/DD-WRT (facil acceso), firmware propietario (UART/SPI)
- **Cameras IP**: RTSP streams, firmware embebido (often MIPS/ARM), Telnet backdoors
- **Home assistants**: Zigbee/Z-Wave sniffing, analisis de hubs

### 1.6 Analisis de Artefactos por Sistema Operativo

#### Windows

| Artefacto | Ubicacion | Informacion |
|-----------|-----------|-------------|
| **Registry Hives** | `C:\Windows\System32\config\`, `%USERPROFILE%\NTUSER.DAT` | Configuracion del sistema, usuarios, software |
| **SAM** | `C:\Windows\System32\config\SAM` | Cuentas de usuario, hashes NTLM |
| **Event Logs (EVTX)** | `C:\Windows\System32\winevt\Logs\` | Eventos del sistema, seguridad, aplicaciones |
| **Prefetch** | `C:\Windows\Prefetch\` | Ejecucion de programas (hasta 8 ultimas) |
| **ShimCache (AppCompatCache)** | Registry: `SYSTEM\CurrentControlSet\Control\Session Manager\AppCompatCache` | Ejecucion de binarios |
| **Amcache.hve** | `C:\Windows\AppCompat\Programs\Amcache.hve` | Inventario de programas, hashes SHA-1 |
| **SRUM** | `C:\Windows\System32\sru\SRUDB.dat` | Recursos del sistema, uso de red por app |
| **Jump Lists / Recent** | `%APPDATA%\Microsoft\Windows\Recent\` | Archivos abiertos recientemente |
| **ShellBags** | Registry: `NTUSER.DAT\...\BagMRU` | Carpetas exploradas (incluso no accesibles) |
| **LNK Files** | `%APPDATA%\Microsoft\Windows\Recent\` | Accesos directos automaticos |
| **Thumbcache** | `C:\Users\*\AppData\Local\Microsoft\Windows\Explorer\` | Miniaturas de imagenes vistas |
| **UsnJrnl ($UsnJrnl)** | NTFS `$Extend\$UsnJrnl` | Log de cambios en archivos (create/delete/modify) |
| **Browser History** | `%LOCALAPPDATA%\Google\Chrome\User Data\` | SQLite: History, Cookies, Login Data |
| **Windows Defender Logs** | `C:\ProgramData\Microsoft\Windows Defender\Scans\History\` | Detecciones de malware |
| **BITS Jobs** | `C:\Windows\System32\qmgr\` | Transferencias en background |

**Herramientas Rust para artefactos Windows:**
- `dfir-toolkit` — CLI para analisis de artefactos Windows
- `winevt-forensic` — Analisis forense de EVTX
- `evtx` (crate) — Parser de EVTX en Rust
- `artemis` — Parser forense cross-platform

#### Linux

| Artefacto | Ubicacion | Informacion |
|-----------|-----------|-------------|
| **syslog / auth.log** | `/var/log/syslog`, `/var/log/auth.log` | Eventos del sistema y autenticacion |
| **bash_history** | `~/.bash_history` | Comandos ejecutados |
| **wtmp / btmp** | `/var/log/wtmp`, `/var/log/btmp` | Logins exitosos y fallidos |
| **lastlog** | `/var/log/lastlog` | Ultimo login de cada usuario |
| **audit.log** | `/var/log/audit/audit.log` | Auditoria del kernel (auditd) |
| **journalctl** | systemd journal | Logs centralizados de systemd |
| **crontabs** | `/etc/crontab`, `/var/spool/cron/` | Tareas programadas |
| **/proc** | `/proc/*/` | Procesos en ejecucion, red, memoria |
| **known_hosts** | `~/.ssh/known_hosts` | Hosts SSH conectados |
| **authorized_keys** | `~/.ssh/authorized_keys` | Claves SSH autorizadas |
| **apt/dnf logs** | `/var/log/apt/`, `/var/log/dnf/` | Instalacion de paquetes |

#### macOS

| Artefacto | Ubicacion | Informacion |
|-----------|-----------|-------------|
| **Unified Logging** | `/var/db/diagnostics/`, `/private/var/db/diagnostics/` | Logs centralizados (OSX 10.12+) |
| **plist files** | `~/Library/Preferences/`, `/Library/Preferences/` | Preferencias de apps y sistema |
| **Spotlight** | `/.Spotlight-V100/` | Indice de busqueda (revela archivos accedidos) |
| **quarantine** | `com.apple.quarantine` xattr | Archivos descargados de internet |
| **TCC.db** | `/Library/Application Support/TCC/TCC.db` | Permisos de privacidad por app |
| **Safari History** | `~/Library/Safari/History.db` | Historial de navegacion |
| **fsevents** | `/.fseventsd/` | Eventos del filesystem |
| **loginwindow** | `/var/db/com.apple.xpc.launchd/` | Sesion de usuario |
| **knowledgeC.db** | `~/Library/Application Support/Knowledge/` | Actividad del usuario (usage predictions) |
| **CoreAnalytics** | `/var/db/analyticsd/` | Telemetria del sistema |

---

## 2. Herramientas Open-Source de Referencia

### 2.1 Suites Forenses Completas

| Herramienta | Lenguaje | Descripcion | URL |
|-------------|----------|-------------|-----|
| **Autopsy / Sleuth Kit** | Java / C | Plataforma forense GUI + libreria CLI. Soporta NTFS, FAT, Ext, HFS+, UFS, YAFFS, etc. | https://www.autopsy.com/ / https://www.sleuthkit.org/ |
| **The Sleuth Kit (TSK)** | C | Coleccion de herramientas CLI para analisis de disk images | https://www.sleuthkit.org/sleuthkit/ |
| **Volatility 3** | Python | Framework lider de memory forensics | https://github.com/volatilityfoundation/volatility3 |
| **Cyber Triage** | — | DFIR automatizado por Sleuth Kit Labs (comercial, eval gratuita) | https://www.cybertriage.com/ |

### 2.2 Disk Forensics

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **dcfldd** | Version mejorada de `dd` con hash en-linea | https://github.com/resurrecting-open-source-projects/dcfldd |
| **ewf-tools** | Herramientas para formato Expert Witness (E01) | https://github.com/libyal/libewf |
| **AFF4** | Advanced Forensic Format v4 | https://github.com/aff4/aff4 |
| **photorec / testdisk** | Recuperacion de archivos y particiones | https://www.cgsecurity.eu/ |
| **Scalpel / Foremost** | File carving | https://github.com/sleuthkit/scalpel |
| **bulk_extractor** | Extraccion de artefactos (emails, URLs, hashes) | https://github.com/simsong/bulk_extractor |
| **NTFS-3G** | Driver NTFS para lectura/escritura en Linux | https://github.com/tuxera/ntfs-3g |
| **libbde / bdetools** | Acceso a volumenes BitLocker | https://github.com/libyal/libbde |
| **libfvde** | Acceso a volumenes FileVault | https://github.com/libyal/libfvde |

### 2.3 Network Forensics

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **Wireshark / TShark** | Analizador de protocolos de red lider mundial | https://www.wireshark.org/ |
| **Zeek** | Framework de analisis de seguridad de red | https://zeek.org/ |
| **Suricata** | Motor IDS/IPS/NSM | https://suricata.io/ |
| **NetworkMiner** | Extraccion pasiva de artefactos de red | https://www.netresec.com/?page=NetworkMiner |
| **ChopShop** | Framework de analisis de red en Python | https://github.com/MITRECND/chopshop |
| **Xplico** | Analisis forense de trafico de red | https://www.xplico.org/ |
| **tcpflow** | Captura de flujos TCP | https://github.com/simsong/tcpflow |
| **argus** | Auditoria de red (flow analysis) | https://github.com/openargus/argus |
| **SiLK** | Suite de analisis de flujos de red (CERT) | https://tools.netsa.cert.org/silk/ |

### 2.4 Mobile Forensics

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **libimobiledevice** | Suite cross-platform para comunicacion con iOS | https://github.com/libimobiledevice |
| **ADB (Android Debug Bridge)** | Interface de debug para Android | https://developer.android.com/tools/adb |
| **Android Backup Extractor** | Extraccion de backups ADB | https://github.com/nelenkov/android-backup-extractor |
| **edl** | Herramienta para modo Qualcomm EDL | https://github.com/bkerler/edl |
| **checkra1n** | Jailbreak basado en checkm8 (iOS) | https://checkra.in/ |
| **ipwndfu** | Exploit de bootrom para iOS | https://github.com/axi0mX/ipwndfu |
| **OBEX / Bluetooth forensics** | Analisis de conexiones Bluetooth | Integrado en herramientas comerciales |

### 2.5 Memory Forensics

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **Volatility 3** | Framework de analisis de memoria (ver seccion 1.2) | https://github.com/volatilityfoundation/volatility3 |
| **AVML** | Adquisicion de memoria para Linux (Rust) | https://github.com/microsoft/avml |
| **WinPMEM** | Adquisicion de memoria para Windows | https://github.com/Velocidex/WinPmem |
| **LiME** | Loadable Image Extractor (modulo de kernel Linux) | https://github.com/504ensicsLabs/LiME |
| **MemProcFS** | Sistema de archivos virtual para analisis de memoria | https://github.com/ufrisk/MemProcFS |
| **Rekall** | Framework de analisis de memoria (Google) | https://github.com/google/rekall |
| **DAMM** | Differential Analysis of Malware in Memory | https://github.com/504ensicsLabs/DAMM |

### 2.6 IoT / Firmware Forensics

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **binwalk** | Analisis y extraccion de firmware | https://github.com/ReFirmLabs/binwalk |
| **FACT** | Firmware Analysis and Comparison Tool | https://fkie-cad.github.io/FACT_core/ |
| **EMBA** | Embedded Analyzer de seguridad | https://github.com/e-m-b-a/emba |
| **Ghidra** | Framework de ingenieria inversa (NSA) | https://ghidra-sre.org/ |
| **radare2 / rizin** | Framework de RE multiplataforma | https://rizin.org/ |
| **OpenOCD** | On-Chip Debugger (JTAG/SWD) | https://openocd.org/ |
| **flashrom** | Lectura/escritura de chips de flash | https://flashrom.org/ |
| **QEMU** | Emulacion para analisis dinamico de firmware | https://www.qemu.org/ |

### 2.7 Log Analysis y Parsing

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **Hayabusa** | Analizador rapido de EVTX (Rust) | https://github.com/Yamato-Security/hayabusa |
| **EvtxECmd** | Parser de EVTX (Eric Zimmerman Tools) | https://github.com/EricZimmerman/evtx |
| **python-evtx** | Parser de EVTX en Python | https://github.com/williballenthin/python-evtx |
| **RegRipper** | Extraccion de datos del Registry de Windows | https://github.com/keydet89/RegRipper3.0 |
| **python-registry** | Parser de Registry en Python | https://github.com/williballenthin/python-registry |
| **log2timeline / plaso** | Generacion de super-timelines forenses | https://github.com/log2timeline/plaso |
| **Timeline Explorer** | Visualizacion de timelines (Eric Zimmerman) | https://ericzimmerman.github.io/ |

### 2.8 Hashing y Integrity

| Herramienta | Descripcion | URL |
|-------------|-------------|-----|
| **hashdeep / md5deep** | Hashing recursivo y comparacion | https://github.com/jessek/hashdeep |
| **blazehash** | Hasher forense Rust: BLAKE3 1640 MB/s, 25 algoritmos, firma Ed25519 | https://github.com/SecurityRonin/blazehash |
| **ssdeep** | Hashing difuso (fuzzy hashing) | https://ssdeep-project.github.io/ssdeep/ |
| **tlsh** | Trend Micro Locality Sensitive Hash | https://github.com/trendmicro/tlsh |

---

## 3. Librerias Rust para Forense

El ecosistema Rust para forense digital ha crecido significativamente (2024-2026). A continuacion, las librerias y herramientas mas relevantes:

### 3.1 Herramientas Rust Completas

| Proyecto | Estrellas | Descripcion | URL |
|----------|-----------|-------------|-----|
| **dfir-toolkit** | 353 | CLI tools para investigacion forense de artefactos Windows | https://github.com/dfir-dd/dfir-toolkit |
| **artemis** | 113 | Parser forense cross-platform en Rust | https://github.com/puffyCid/artemis |
| **masstin** | 24 | Parser masivo multi-plataforma, genera timelines y grafos (Neo4j/Memgraph) | https://github.com/jupyterj0nes/masstin |
| **blazehash** | 5 | Hasher forense: BLAKE3 a 1640 MB/s, 25 algoritmos, firma post-cuantica | https://github.com/SecurityRonin/blazehash |
| **chat4n6** | 4 | Extraccion forense de WhatsApp, Signal, Telegram con recuperacion SQLite de 8 capas | https://github.com/SecurityRonin/chat4n6 |
| **winevt-forensic** | 4 | Suite forense EVTX: carving de registros corruptos, deteccion de manipulacion | https://github.com/SecurityRonin/winevt-forensic |
| **memory-forensic** | 1 | Analisis de dumps de memoria Linux + Windows desde un binario estatico Rust | https://github.com/SecurityRonin/memory-forensic |
| **sqlite-forensic** | 1 | Libreria forense SQLite: lectura b-tree/freelist/WAL + carver de registros borrados | https://github.com/SecurityRonin/sqlite-forensic |
| **vhdx-forensic** | 0 | Lector y analizador forense de VHDX (Hyper-V) | https://github.com/SecurityRonin/vhdx-forensic |
| **analysisloom** | 1 | Estacion de trabajo forense: NTFS browser, file carving, timeline, keyword search (Tauri v2 + SvelteKit) | https://github.com/YSF-Studio/analysisloom |
| **collectionloom** | 1 | Toolkit de adquisicion forense: disk imaging, RAM capture, write blocker, chain of custody (Tauri v2 + SvelteKit) | https://github.com/YSF-Studio/collectionloom |
| **venin-dfir** | 0 | Toolkit CLI de forense: parsing de artefactos, workflows de adquisicion, reconstruccion de timeline | https://github.com/Venin-Client-Systems/venin-dfir |
| **searchlight** | 4 | File carving de alto rendimiento | https://github.com/Will-Banksy/searchlight |
| **rust-stego** | 4 | Deteccion/extraccion de esteganografia (LSB, audio, video, texto) | https://github.com/6hundred9/rust-stego |
| **WraithRun** | 2 | Runtime agentic de operaciones cyber en Rust con ONNX | https://github.com/sankpal-shreyas/WraithRun |

### 3.2 Crates Rust para Integracion

| Crate | Funcion | URL |
|-------|---------|-----|
| **evtx** | Parser de Windows Event Log (EVTX) | https://crates.io/crates/evtx |
| **ntfs** | Parser de filesystem NTFS | https://crates.io/crates/ntfs |
| **mft** | Parser de Master File Table (NTFS) | https://crates.io/crates/mft |
| **sqlite-forensic** | Lectura forense de SQLite (b-tree, WAL, freelist, carving) | https://github.com/SecurityRonin/sqlite-forensic |
| **blake3** | Hashing BLAKE3 (1640+ MB/s) | https://crates.io/crates/blake3 |
| **sha2** | SHA-256 / SHA-512 | https://crates.io/crates/sha2 |
| **yara-x** | Motor YARA en Rust (rendimiento superior) | https://crates.io/crates/yara-x |
| **avml** | Adquisicion de memoria Linux | https://github.com/microsoft/avml |
| **object** | Parsing de formatos de objetos (ELF, PE, Mach-O) | https://crates.io/crates/object |
| **goblin** | Parser de binarios ELF/PE/Mach-O | https://crates.io/crates/goblin |
| **plist** | Parser de Apple Property Lists | https://crates.io/crates/plist |
| **winreg** | Acceso a Registry de Windows | https://crates.io/crates/winreg |
| **chrono / time** | Manejo de timestamps forenses (UTC, FILETIME, epoch) | https://crates.io/crates/chrono |
| **pcap-file-tokio** | Lectura/escritura de archivos PCAP | https://crates.io/crates/pcap-file-tokio |
| **etherparse** | Parsing de paquetes de red | https://crates.io/crates/etherparse |

### 3.3 Librerias C/C++ Integrables via FFI

| Libreria | Funcion | URL |
|----------|---------|-----|
| **libtsk** | Sleuth Kit C library — analisis de disk images | https://github.com/sleuthkit/sleuthkit |
| **libewf** | Lectura/escritura de formato EWF (E01) | https://github.com/libyal/libewf |
| **libvmdk** | Acceso a VMDK | https://github.com/libyal/libvmdk |
| **libvhdi** | Acceso a VHDX | https://github.com/libyal/libvhdi |
| **libbde** | Acceso a BitLocker | https://github.com/libyal/libbde |
| **libfvde** | Acceso a FileVault | https://github.com/libyal/libfvde |
| **libluksde** | Acceso a LUKS | https://github.com/libyal/libluksde |
| **libaff4** | Formato AFF4 | https://github.com/aff4/libaff4 |
| **sleuthkit** | File system analysis | https://www.sleuthkit.org/ |

---

## 4. Librerias JavaScript/TypeScript para Visualizacion Forense

| Libreria | Funcion | URL |
|----------|---------|-----|
| **D3.js** | Visualizacion de datos (timelines, grafos, heatmaps) | https://d3js.org/ |
| **vis.js / vis-timeline** | Timelines interactivas | https://visjs.org/ |
| **Cytoscape.js** | Grafos de red y relaciones | https://cytoscape.org/ |
| **Sigma.js** | Visualizacion de grafos grandes (WebGL) | https://www.sigmajs.org/ |
| **Plotly.js** | Graficos interactivos (histogramas, scatter, heatmaps) | https://plotly.com/javascript/ |
| **ECharts** | Graficos de alto rendimiento (Apache) | https://echarts.apache.org/ |
| **Three.js** | Visualizacion 3D (hex dumps, filesystem maps) | https://threejs.org/ |
| **AG Grid** | Tablas de datos de alto rendimiento | https://www.ag-grid.com/ |
| **React Flow** | Diagramas de flujo interactivos (cadenas de procesos) | https://reactflow.dev/ |
| **Leaflet / Mapbox** | Mapas para geolocalizacion de evidencia | https://leafletjs.com/ |
| **pdfmake / jsPDF** | Generacion de informes PDF en cliente | https://pdfmake.github.io/ |
| **Mark.js** | Resaltado de texto (keyword search en resultados) | https://markjs.io/ |
| **Hex Fiend (web)** | Visualizacion hex en browser | https://ridiculousfish.com/hexfiend/ |

### Frameworks de UI para Dashboard Forense

| Framework | Uso | URL |
|-----------|-----|-----|
| **Tauri v2** | Desktop app con Rust backend + WebView frontend | https://tauri.app/ |
| **Electron** | Desktop app con Node.js backend | https://www.electronjs.org/ |
| **Next.js** | Web app forense (SSR/SSG para informes) | https://nextjs.org/ |
| **SvelteKit** | Web app ligera y rapida | https://kit.svelte.dev/ |

---

## 5. Fuentes y Papers Tecnicos

### 5.1 DFRWS (Digital Forensics Research Workshop)

- **Sitio**: https://www.dfrws.org/
- **Proceedings**: https://www.dfrws.org/proceedings
- **Topics**: Memory forensics, mobile forensics, anti-forensics, cloud forensics, IoT forensics
- **DFRWS EU**: Conferencia europea anual

### 5.2 SANS Institute

- **White Papers**: https://www.sans.org/white-papers/
- **Categoria DFIR**: 375+ white papers (actualizado junio 2026)
- **Papers recientes destacados**:
  - "From Alert to Evidence: Evaluating AI Agents for Cyber Forensic Triage" (Jun 2026)
  - "Know Your Blind Spots: Better Visibility Through EDR Policy Hardening" (Jun 2026)
  - "The State of Detection Engineering 2026" (Jun 2026)
- **SANS FOR500-508**: Cursos de referencia en forense digital
- **ISC Handler diaries**: https://isc.sans.edu/diary/

### 5.3 Black Hat / DEF CON

- **Black Hat Briefings**: https://www.blackhat.com/briefings.html
- **DEF CON Talks**: https://www.defcon.org/html/links/dc-archives.html
- **Topics relevantes**: Firmware exploitation, TPM attacks, mobile exploitation, cloud forensics

### 5.4 Otras Fuentes Academicas

| Fuente | URL | Descripcion |
|--------|-----|-------------|
| **ACM Digital Library** | https://dl.acm.org/ | Papers de CSIIRW (CyberSecurity and Information Integrity Research Workshop) |
| **IEEE Xplore** | https://ieeexplore.ieee.org/ | Papers de seguridad y forense |
| **NIST Publications** | https://csrc.nist.gov/publications | Guias y estandares de forense digital |
| **ENISA Publications** | https://www.enisa.europa.eu/ | Agencia de ciberseguridad de la UE |
| **arXiv (cs.CR)** | https://arxiv.org/list/cs.CR/recent | Pre-prints de seguridad y criptografia |
| **First Monday** | https://firstmonday.org/ | Revision por pares sobre temas digitales |
| **Hackmeeting / QuedadasHack** | https://hackmeeting.org/ | Comunidad hacker hispana, charlas forenses |
| **RootedCon** | https://www.rootedcon.com/ | Conferencia de ciberseguridad en Espana |

### 5.5 Blogs y Recursos de Referencia

| Blog/Autor | URL | Especialidad |
|------------|-----|-------------|
| **Sleuth Kit Blog** | https://www.autopsy.com/blog/ | Disk forensics, Autopsy updates |
| **Volatility Labs Blog** | https://volatility-labs.blogspot.com/ | Memory forensics |
| **FireEye / Mandiant** | https://www.mandiant.com/resources/blog | Threat intelligence, DFIR |
| **CrowdStrike Blog** | https://www.crowdstrike.com/blog/ | Endpoint security, forensics |
| **SANS DFIR Blog** | https://www.sans.org/blog/?focus-area=digital-forensics-and-incident-response | DFIR techniques |
| **Eric Zimmerman Tools** | https://ericzimmerman.github.io/ | Herramientas forenses Windows |
| **13Cubed** | https://www.13cubed.com/ | Windows forensics video tutorials |
| **This Week in 4n6** | https://thisweekin4n6.wordpress.com/ | Newsletter semanal de forense |

---

## 6. Anti-Forens y Contramedidas

### 6.1 Tecnicas de Anti-Forens

| Tecnica | Descripcion | Dificultad |
|---------|-------------|-----------|
| **Data Destruction / Wiping** | Borrado seguro con sobreescritura (DoD 5220.22-M, Gutmann) | Media |
| **Encryption** | Cifrado de disco completo (BitLocker, VeraCrypt, LUKS) | Media |
| **Steganography** | Ocultar datos en imagenes, audio, video | Media-Alta |
| **Timestomping** | Modificacion de timestamps (MAC times) para confundir analisis | Baja |
| **Log Clearing / Manipulation** | Borrado o alteracion de logs del sistema | Baja |
| **File name spoofing** | Cambiar extensiones o nombres para ocultar contenido | Baja |
| **Metadata manipulation** | Alterar metadatos de archivos (EXIF, timestamps NTFS) | Media |
| **Rootkits** | Ocultar procesos, archivos, conexiones a nivel de kernel | Alta |
| **Memory-only malware** | Malware que solo opera en RAM, sin persistencia en disco | Alta |
| **Living off the Land (LotL)** | Usar herramientas nativas del sistema para evitar deteccion | Media |
| **Alternate Data Streams (ADS)** | Ocultar datos en NTFS ADS | Baja |
| **Volume Shadow Copy deletion** | Eliminar copias de sombra para destruir evidencia | Baja |
| **USN Journal manipulation** | Alterar o limpiar el USN Journal de NTFS | Media |
| **Anti-VM / Anti-Sandbox** | Detectar entornos de analisis y evadir | Media-Alta |
| **Packing / Obfuscation** | Empaquetar binarios para evadir analisis estatico | Media |

### 6.2 Contramedidas

| Anti-Forense | Contramedida |
|--------------|-------------|
| **Timestomping** | Analizar `$STANDARD_INFORMATION` vs `$FILE_NAME` en MFT (discrepancias revelan manipulacion) |
| **Log clearing** | Buscar gaps en secuencias de Event IDs; analizar `evtx` con `winevt-forensic` para detectar registros faltantes |
| **Encryption** | Adquisicion de memoria RAM para extraer claves; TPM sniffing; analisis de hibernacion |
| **Steganography** | Analisis estadistico de entropia; herramientas `stegdetect`, `steghide`, `rust-stego` |
| **Rootkits** | Memory forensics con Volatility 3 / `memory-forensic`; cross-view detection |
| **Memory-only malware** | Adquisicion rapida de RAM antes de apagar; analisis con Volatility 3 `malfind`, `yarascan` |
| **ADS** | `streams` (Sleuth Kit), `dir /r` en Windows, analisis MFT |
| **USN Journal deletion** | Analisis de `$UsnJrnl`残留; correlacion con `$MFT` y `$LogFile` |
| **Packing** | Analisis dinamico en sandbox; unpacking con Ghidra/radare2; deteccion de entropy alta |
| **Anti-VM** | Analisis en hardware real; deteccion de checks anti-VM en codigo |

---

## 7. Cadena de Custodia Digital — Normativas

### 7.1 ISO 27037:2012

**Guidelines for identification, collection, acquisition and preservation of digital evidence**

- Identificacion de evidencia digital
- Documentacion del proceso de identificacion
- Recoleccion con herramientas que no alteren la evidencia
- Uso de write-blockers para almacenamiento
- Hash de verificacion (SHA-256 minimo) antes y despues de la adquisicion
- Registro de todos los manipuladores de la evidencia
- Almacenamiento seguro con control de acceso

### 7.2 NIST SP 800-86

**Guide to Integrating Forensic Techniques into Incident Response**

- **Fases**: Collection -> Examination -> Analysis -> Reporting
- Generacion de hash en el momento de adquisicion
- Documentacion de cada paso con timestamps
- Uso de herramientas validadas y aceptadas
- Mantenimiento de cadena de custodia documentada
- Proteccion contra alteracion de evidencia

### 7.3 ISO 27042:2015

**Legal admissibility and analysis of digital evidence**

- Analisis forense con metodos reproducibles
- Documentacion de hallazgos con referencias a herramientas usadas
- Validacion de resultados por segundo examinador
- Generacion de informes con nivel de certeza

### 7.4 ISO 27043:2015

**Incident investigation process**

- Procedimientos de investigacion estandarizados
- Priorizacion de evidencia
- Analisis iterativo e incremental

### 7.5 SWGDE (Scientific Working Group on Digital Evidence)

- **Best Practices**: https://www.swgde.org/
- Estandares para admision de evidencia digital en tribunales US
- Validacion de herramientas forenses
- Control de calidad de laboratorios

### 7.6 Mejores Practicas para Cadena de Custodia

```
1. IDENTIFICACION
   - Documentar escena: fotos, notas, diagramas
   - Identificar fuentes de evidencia (discos, USB, telefonos, nube)
   - Fotografias con referencia de escala y orientacion

2. ADQUISICION
   - Usar write-blocker hardware (Tableau, WiebeTech)
   - Crear imagen bit-a-bit (no copia logica)
   - Generar hash SHA-256 + BLAKE3 de la imagen
   - Verificar hash inmediatamente despues de la adquisicion
   - Documentar: fecha, hora, examinador, herramienta, hash

3. PRESERVACION
   - Almacenar original en lugar seguro (caja fuerte, evidence locker)
   - Trabajar SIEMPRE sobre copias, nunca sobre el original
   - Registrar cada acceso a la evidencia
   - Control de temperatura y humedad para medios fisicos

4. TRANSPORTE
   - Documentar cada transferencia de custodia
   - Usar sellos de seguridad en embalajes
   - Registrar: quien, cuando, por que, destino

5. ANALISIS
   - Documentar cada comando ejecutado
   - Registrar timestamps de inicio y fin de cada analisis
   - Usar herramientas validadas y versionadas
   - Mantener notas de trabajo detalladas

6. REPORT
   - Incluir toda la cadena de custodia en el informe
   - Documentar metodologia y herramientas con versiones
   - Incluir hashes de verificacion
   - Distinguir entre hechos y opiniones
```

---

## 8. Formatos de Informe Forense Estandar

### 8.1 Estructura de Informe Forense (Aceptado en Tribunales)

```
INFORME DE ANALISIS FORENSE DIGITAL
=====================================

1. INFORMACION DEL CASO
   - Numero de caso / expediente
   - Fecha de asignacion
   - Solicitante (fiscal, juez, abogado, empresa)
   - Tipo de caso (fraude, cibercrimen, etc.)

2. EXAMINADOR
   - Nombre completo del examinador
   - Certificaciones (GCFA, GCFE, EnCE, ACE, etc.)
   - Numero de colegiado (si aplica)
   - Experiencia relevante

3. CADENA DE CUSTODIA
   - Tabla cronologica de todos los manipuladores
   - Fecha/hora de cada transferencia
   - Motivo de cada manipulacion
   - Firma del responsable

4. EVIDENCIA EXAMINADA
   - Lista de dispositivos con:
     * Marca, modelo, numero de serie
     * Capacidad de almacenamiento
     * Tipo de interfaz (SATA, NVMe, USB)
   - Imagenes forenses con:
     * Formato (E01, AFF4, raw)
     * Hash SHA-256 del original
     * Hash SHA-256 verificado post-adquisicion
     * Herramienta de adquisicion y version
     * Fecha/hora de adquisicion

5. HERRAMIENTAS UTILIZADAS
   - Nombre y version de cada herramienta
   - Validacion de la herramienta (si fue verificada)
   - Configuracion y parametros usados

6. METODOLOGIA
   - Descripcion del proceso de analisis
   - Criterios de busqueda (keywords, hashes, fechas)
   - Artefactos examinados

7. HALLAZGOS
   - Lista de hallazgos con:
     * Descripcion del artefacto
     * Ubicacion (path, offset, registro)
     * Timestamps relevantes
     * Hash del archivo (si aplica)
     * Relevancia para la investigacion
   - Evidencia multimedia (capturas de pantalla)
   - Timeline de eventos

8. CONCLUSIONES
   - Resumen de hallazgos principales
   - Nivel de certeza (confirmado, probable, posible)
   - Limitaciones del analisis
   - Recomendaciones

9. ANEXOS
   - Glosario de terminos tecnicos
   - Capturas de pantalla de herramientas
   - Logs de herramientas
   - Certificados de hash
   - Referencias a estandares aplicados

10. DECLARACION DEL EXAMINADOR
    - "Declaro que la evidencia fue examinada..."
    - Firma y fecha
    - Sello profesional (si aplica)
```

### 8.2 Campos Obligatorios

| Campo | Descripcion | Obligatorio |
|-------|-------------|:-----------:|
| **Hash SHA-256** | Huella digital de cada evidencia y archivo relevante | SI |
| **Timestamps** | Fecha/hora UTC de cada accion y hallazgo | SI |
| **Examinador** | Identificacion completa y certificaciones | SI |
| **Cadena de custodia** | Registro ininterrumpido de manipulacion | SI |
| **Herramientas** | Nombre, version y configuracion | SI |
| **Metodologia** | Descripcion del proceso seguido | SI |
| **Hallazgos** | Evidencia encontrada con contexto | SI |
| **Conclusiones** | Interpretacion con nivel de certeza | SI |
| **Limitaciones** | Restricciones del analisis | SI |

### 8.3 Referencias de Organismos

| Organismo | Estandar de Informe | URL |
|-----------|-------------------|-----|
| **FBI (LAB-CRT)** | Scientific Working Group on Digital Evidence (SWGDE) | https://www.swgde.org/ |
| **Guardia Civil (GTD)** | Grupo de Delitos Telematicos — procedimientos internos + ISO 27037 | https://www.guardiacivil.es/ |
| **INTERPOL** | Digital Forensics Standards — guia de mejores practicas | https://www.interpol.int/ |
| **Europol** | European Cybercrime Centre (EC3) — estandares europeos | https://www.europol.europa.eu/ |
| **NIST** | SP 800-86, SP 800-61 | https://csrc.nist.gov/ |
| **ENISA** | Good Practice Guide for Digital Forensics | https://www.enisa.europa.eu/ |

---

## 9. Formatos de Intercambio

### 9.1 STIX/TAXII

**Structured Threat Information Expression / Trusted Automated Exchange of Intelligence Information**

- **STIX 2.1**: Estandar OASIS para representar threat intelligence
  - Objetos: Indicators, Malware, Attack Patterns, Observables, etc.
  - Relaciones entre objetos (SROs)
  - Bundles como contenedores de intercambio
- **TAXII 2.1**: Protocolo de transporte para STIX sobre HTTPS
  - Collections, Channels, API endpoints
  - Autenticacion via API keys o OAuth
- **Uso en forense**: Intercambio de IOCs (Indicators of Compromise) entre organizaciones

```json
{
  "type": "indicator",
  "spec_version": "2.1",
  "id": "indicator--a932fcc6-e032-11e6-bf01-fe55135034f3",
  "created": "2026-06-12T00:00:00Z",
  "pattern": "[file:hashes.'SHA-256' = 'aec070645fe53...']",
  "pattern_type": "stix",
  "valid_from": "2026-06-12T00:00:00Z"
}
```

### 9.2 ADF (Advanced Data Format)

- Formato desarrollado por ADF Solutions (ahora parte de Magnet Forensics)
- Contenedor unico para datos forenses multiples
- Soporta imagenes de disco, archivos, metadata
- Indexacion para busqueda rapida
- Usado por Autopsy como formato de caso

### 9.3 Otros Formatos de Intercambio

| Formato | Descripcion | Uso |
|---------|-------------|-----|
| **DFXML (Digital Forensics XML)** | Representacion de archivos y filesystems en XML | Intercambio de metadatos de disk images |
| **AF (Advanced Forensic Format)** | Formato abierto de imagenes forenses (AFF4) | Adquisicion y almacenamiento |
| **E01 (Expert Witness)** | Formato estandar de imagenes forenses con metadatos | Intercambio entre herramientas |
| **CAS (Cellebrite)** | Formato de extraccion de dispositivos moviles | Mobile forensics (comercial) |
| **UFED** | Universal Forensic Extraction Device format | Cellebrite extraction reports |
| **MAGNET** | Formato de caso de Magnet AXIOM | Commercial forensics |
| **JSON/CSV** | Formatos genericos para exportacion de hallazgos | Integracion con SIEM/SOAR |
| **OpenIOC** | Open Indicators of Compromise (Mandiant) | Intercambio de IOCs |
| **MAEC** | Malware Attribute Enumeration and Characterization | Descripcion de malware |
| **CybOX** | Cyber Observable eXpression | Observables de ciberseguridad |

### 9.4 MITRE ATT&CK para Correlacion

```
Tactica -> Tecnica -> Sub-tecnica -> Procedimiento
  TA0001 -> T1059 -> T1059.001 -> PowerShell execution
  TA0003 -> T1078 -> T1078.001 -> Default account abuse
  TA0005 -> T1070 -> T1070.001 -> Clear Windows Event Logs
```

---

## 10. Recomendaciones para ForensatorAAP

### 10.1 Arquitectura Sugerida

```
ForensatorAAP
├── Core (Rust)
│   ├── Acquisition Engine
│   │   ├── Disk imaging (raw, E01, AFF4)
│   │   ├── Memory acquisition (AVML integration)
│   │   ├── Mobile triage (ADB, libimobiledevice FFI)
│   │   └── Network capture (pcap, libpcap FFI)
│   ├── Analysis Engine
│   │   ├── Artifact parsers (Windows, Linux, macOS)
│   │   ├── Memory forensics (Volatility 3 FFI o nativo Rust)
│   │   ├── File carving (scalpel-like en Rust)
│   │   ├── Hash engine (BLAKE3 + SHA-256)
│   │   └── YARA scanning (yara-x)
│   ├── Timeline Engine
│   │   ├── Super-timeline (plaso-like)
│   │   └── Correlation engine
│   ├── Reporting Engine
│   │   ├── PDF generation
│   │   ├── STIX/TAXII export
│   │   └── Court-ready templates
│   └── Chain of Custody
│       ├── Audit log (inmutable)
│       ├── Hash verification
│       └── Evidence tracking
│
├── Frontend (React/Next.js o SvelteKit)
│   ├── Dashboard principal
│   ├── Timeline visualizer (vis-timeline / D3.js)
│   ├── Hex viewer
│   ├── File browser
│   ├── Artifact viewer
│   ├── Network flow visualizer (Cytoscape.js)
│   └── Report generator
│
└── Integration Layer
    ├── Volatility 3 (Python subprocess o API)
    ├── Sleuth Kit (FFI a libtsk)
    ├── Wireshark/TShark (CLI integration)
    └── External tools (Ghidra, radare2)
```

### 10.2 Prioridades de Desarrollo

| Fase | Componente | Justificacion |
|------|-----------|---------------|
| **Fase 1** | Disk acquisition + hashing | Base de toda investigacion forense |
| **Fase 2** | Windows artifact parsers | Mayor volumen de casos |
| **Fase 3** | Timeline engine | Correlacion de eventos |
| **Fase 4** | Memory forensics integration | Análisis de malware avanzado |
| **Fase 5** | Mobile forensics | Crecimiento de dispositivos moviles |
| **Fase 6** | Network forensics | Analisis de trafico |
| **Fase 7** | IoT/Firmware | Nicho especializado |
| **Fase 8** | Reporting + STIX/TAXII | Interoperabilidad |

### 10.3 Crates Rust Prioritarios

```toml
[dependencies]
# Hashing
blake3 = "1"
sha2 = "0.10"

# Filesystem parsing
ntfs = "0.5"
mft = "0.6"

# Windows artifacts
evtx = "0.11"
winreg = "0.55"

# SQLite forensics
rusqlite = "0.31"

# Binary parsing
goblin = "0.8"
object = "0.36"

# Network
etherparse = "0.15"
pcap-file-tokio = "0.3"

# YARA
yara-x = "0.4"

# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"

# Async runtime
tokio = { version = "1", features = ["full"] }

# CLI
clap = { version = "4", features = ["derive"] }

# Logging
tracing = "0.1"
```

---

## Referencias Cruzadas

| Tema | Referencia Principal | URL |
|------|---------------------|-----|
| Memory Forensics | Volatility 3 | https://github.com/volatilityfoundation/volatility3 |
| Disk Forensics | Autopsy / Sleuth Kit | https://www.autopsy.com/ |
| Network Forensics | Wireshark | https://www.wireshark.org/ |
| iOS Forensics | libimobiledevice | https://github.com/libimobiledevice |
| Android Forensics | ADB + EDL tools | https://developer.android.com/tools/adb |
| Firmware Analysis | binwalk + Ghidra | https://github.com/ReFirmLabs/binwalk |
| Rust Forensics | dfir-toolkit | https://github.com/dfir-dd/dfir-toolkit |
| Timeline | plaso / log2timeline | https://github.com/log2timeline/plaso |
| Standards | NIST SP 800-86 | https://csrc.nist.gov/publications/detail/sp/800-86/final |
| ISO 27037 | ISO/IEC 27037:2012 | https://www.iso.org/standard/44381.html |
| STIX/TAXII | OASIS Open | https://oasis-open.github.io/cti-documentation/ |
| SANS DFIR | SANS White Papers | https://www.sans.org/white-papers/ |
| DFRWS | DFRWS Proceedings | https://www.dfrws.org/proceedings |

---

> **Documento generado por RESEARCH INTEL para ForensatorAAP**
> **Fecha**: 12 de junio de 2026
> **Version**: 1.0
> **Clasificacion**: Interno — Equipo de Desarrollo

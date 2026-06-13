# Herramientas Forenses Integradas

## Instalacion

### Linux (Ubuntu/Debian)

```bash
./scripts/setup.sh
```

### Windows

```powershell
.\scripts\setup.ps1
```

### macOS

```bash
./scripts/setup.sh
```

## Verificacion

```bash
./scripts/verify-forensic-tools.sh
```

## Herramientas por Modulo

### Disk Imaging

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| dd | Raw imaging | `dd if=<src> of=<dest> bs=4M` |
| dc3dd | Imaging con hashlog | `dc3dd if=<src> of=<dest> hash=sha256` |
| affcopy | AFF4 format | `affcopy <src> <dest>` |

### Filesystem Analysis (SleuthKit)

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| mmls | Tabla de particiones | `mmls <image>` |
| fsstat | Detalles del filesystem | `fsstat <image>` |
| fls | Listar archivos | `fls -r <image>` |
| istat | Metadatos de inode | `istat <image> <inode>` |
| icat | Extraer contenido | `icat <image> <inode>` |
| ils | Listar inodes | `ils <image>` |

### File Carving

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| PhotoRec | Recuperacion por firmas | `photorec /cmd <image> <dest>` |
| TestDisk | Recuperacion de particiones | `testdisk <image>` |

### Memory Forensics

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| Volatility 3 | Analisis de memoria | `vol -f <image> <plugin>` |
| LiME | Adquisicion memoria Linux | `insmod lime.ko path=<output> format=raw` |
| WinPMem | Adquisicion memoria Windows | `winpmem.exe <output>` |

### Mobile Forensics

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| ADB | Extraccion Android | `adb pull /data <dest>`, `adb shell` |
| libimobiledevice | Extraccion iOS | `idevicebackup2 backup <dest>` |
| ifuse | Montar filesystem iOS | `ifuse <mountpoint>` |

### Network Forensics

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| tshark | Analisis PCAP | `tshark -r <pcap> -z <stats>` |

### Firmware/IoT

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| binwalk | Analisis de firmware | `binwalk -e <firmware>` |

### OS Artifacts

| Herramienta | Uso | Comando |
|-------------|-----|---------|
| hivexregedit | Parsing de Registry | `hivexregedit --export <hive> <key>` |
| evtxdump | Windows Event Logs | `evtxdump.py <evtx_file>` |

## Docker

El entorno Docker incluye todas las herramientas preinstaladas:

```bash
# Iniciar entorno de desarrollo
docker-compose -f docker-compose.dev.yml up -d

# El contenedor tiene acceso a dispositivos USB (modo privileged)
# Los directorios evidence/, reports/ y temp/ se montan como bind mounts
```

## CI/CD

El pipeline de CI/CD incluye dos jobs adicionales:

- **forensic-tools-check**: Verifica que todas las herramientas se instalan correctamente
- **forensic-integration-test**: Crea una imagen de prueba y ejecuta SleuthKit y dc3dd

## Requisitos de Sistema

- RAM minima: 8GB (16GB recomendado)
- Disco: 100GB libre minimo
- USB 3.0 para adquisicion rapida
- Permisos root/admin para acceso a dispositivos
- Python 3.8+ para Volatility 3 y python-evtx

## Notas por Plataforma

### Linux
- Requiere grupo `plugdev` para acceso USB
- LiME se compila como modulo de kernel (`lime.ko`)
- Algunas herramientas requieren `sudo`

### Windows
- WinPMem requiere privilegios de administrador
- SleuthKit se instala via Chocolatey
- WinPMem se descarga automaticamente a `C:\Tools\winpmem.exe`

### macOS
- Algunas herramientas no disponibles en Homebrew (hivex)
- LiME no es compatible con macOS (usar herramientas alternativas)
- Acceso a dispositivos USB requiere autorizacion del sistema

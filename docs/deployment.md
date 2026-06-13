# Guia de Despliegue - ForensatorAAP

## Requisitos del Sistema

### Hardware minimo

| Componente | Minimo | Recomendado |
|-----------|--------|-------------|
| CPU | x86_64 dual-core 2.0 GHz | x86_64 quad-core 3.0+ GHz |
| RAM | 8 GB | 16 GB+ |
| Disco | 500 MB (app) + espacio para evidencia | 2 GB + SSD para evidencia |
| GPU | Integrada (para aceleracion WebView) | Dedicada (analisis GPU) |

### Software

| Componente | Version |
|-----------|---------|
| Windows | 10 (1903+) / 11 |
| Linux | Ubuntu 22.04+, Fedora 38+, Debian 12+ |
| macOS | 12 (Monterey)+ |
| WebView2 (Windows) | Incluido en Windows 10/11 |
| WebKitGTK (Linux) | 2.38+ |

## Instalacion

### Windows

1. Descargar el instalador `.msi` o `.exe` (NSIS) desde la pagina de releases
2. Ejecutar el instalador y seguir el asistente
3. La aplicacion se instala en `%LOCALAPPDATA%\ForensatorAAP`
4. Crear accesos directos desde el menu inicio

### Linux

#### Debian/Ubuntu (.deb)
```bash
sudo dpkg -i forensator-aap_*.deb
sudo apt-get install -f  # resolver dependencias si es necesario
```

#### AppImage (cualquier distribucion)
```bash
chmod +x forensator-aap_*.AppImage
./forensator-aap_*.AppImage
```

### macOS

1. Descargar el archivo `.dmg`
2. Abrir y arrastrar ForensatorAAP a Aplicaciones
3. Primer inicio: hacer clic derecho > Abrir (bypass Gatekeeper)

## Configuracion de Herramientas Externas

ForensatorAAP requiere las siguientes herramientas para funcionalidad completa:

### Herramientas requeridas

| Herramienta | Uso | Instalacion |
|------------|-----|-------------|
| dd / dc3dd | Adquisicion de imagenes forenses | Incluido en Linux; dc3dd via Chocolatey en Windows |
| Volatility 3 | Analisis de memoria volatil | `pip install volatility3` |
| tshark | Analisis de trafico de red | Incluido con Wireshark |
| binwalk | Analisis de firmware | `apt install binwalk` / `pip install binwalk` |
| ADB | Adquisicion de dispositivos Android | Android SDK Platform Tools |

### Configurar rutas

Editar `config/tools.json` con las rutas correctas:

```json
{
  "tools": {
    "volatility3": { "path": "C:\\Python311\\Scripts\\vol.exe" },
    "tshark": { "path": "C:\\Program Files\\Wireshark\\tshark.exe" },
    "adb": { "path": "C:\\platform-tools\\adb.exe" }
  }
}
```

### Verificacion

La aplicacion verifica automaticamente la disponibilidad de las herramientas al inicio.
El estado se muestra en el panel de configuracion > Herramientas.

## Primeros Pasos

1. **Crear un caso nuevo**: Menu principal > Nuevo caso > Introducir metadata del caso
2. **Adquirir evidencia**: Seleccionar fuente (disco, memoria, red, movil) > Configurar parametros > Iniciar adquisicion
3. **Verificar integridad**: Los hashes (SHA-256, MD5) se calculan automaticamente durante la adquisicion
4. **Analizar**: Seleccionar tipo de analisis (archivos, memoria, red, movil) > Ejecutar
5. **Generar informe**: Resultados > Generar informe > Seleccionar plantilla > Exportar (PDF/HTML)

## Estructura de Datos

```
ForensatorAAP/
  evidence/       Evidencia digital (inbox, active, archived, quarantine)
  reports/        Informes forenses (templates, drafts, final, output)
  temp/           Archivos temporales de analisis
  config/         Configuracion (tools.json, settings.json)
  logs/           Logs (app, forensic, audit)
  forensator.db   Base de datos SQLite (casos, evidencia, cadena de custodia)
```

## Troubleshooting

### La aplicacion no inicia (Windows)

- Verificar que WebView2 esta instalado: `Get-ItemProperty "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BEB-E154F8FFCD6A}"`
- Instalar WebView2: https://developer.microsoft.com/en-us/microsoft-edge/webview2/
- Ejecutar como administrador si hay problemas de permisos

### Error de dependencias (Linux)

```bash
sudo apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1
```

### Herramienta forense no encontrada

1. Verificar que la herramienta esta instalada: `where <herramienta>` (Windows) o `which <herramienta>` (Linux)
2. Actualizar `config/tools.json` con la ruta correcta
3. Reiniciar la aplicacion

### Base de datos corrupta

1. Cerrar la aplicacion
2. Hacer copia de `forensator.db`
3. Eliminar `forensator.db`, `forensator.db-shm`, `forensator.db-wal`
4. Reiniciar la aplicacion (se crea una BD nueva)
5. Importar datos desde la copia si es necesario

### Problemas de rendimiento con imagenes grandes

- Usar formato E01 (compress) en lugar de raw para imagenes > 10 GB
- Configurar directorio temporal en un SSD
- Aumentar memoria asignada en `config/settings.json`

### Volatility 3 no funciona

- Requiere Python 3.8+
- Verificar: `python --version` y `pip show volatility3`
- Instalar perfiles de simbolos Windows: descargar de https://github.com/volatilityfoundation/symbol-tables

## Actualizaciones

ForensatorAAP incluye actualizacion automatica. Al iniciar, verifica si hay una nueva version disponible.

Para actualizacion manual:
1. Descargar la nueva version desde la pagina de releases
2. Instalar sobre la version existente (los datos se conservan)
3. Verificar la version en Ayuda > Acerca de

## Seguridad

- La base de datos SQLite se almacena localmente
- Las credenciales se almacenan con bcrypt
- Los logs de auditoria registran todas las acciones del usuario
- La evidencia nunca sale del equipo local salvo configuracion explicita de red
- CSP estricto en la interfaz web (no se cargan recursos externos)
- Todos los hashes se calculan con SHA-256 y MD5 para verificacion de integridad

## Cumplimiento Normativo

ForensatorAAP cumple con:
- **ISO 27037**: Identificacion, recopilacion y preservacion de evidencia digital
- **ISO 27042**: Directrices para el analisis e interpretacion de evidencia digital
- **ISO 27043**: Principios y procesos de investigacion de incidentes
- **NIST SP 800-86**: Guide to Integrating Forensic Techniques into Incident Response
- **NIST SP 800-101**: Guidelines on Mobile Device Forensics
- **SWGDE**: Scientific Working Group on Digital Evidence (mejores practicas)
- **RFCE**: Requisitos de informes para fuerzas y cuerpos de seguridad del estado

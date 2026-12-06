# TOOL VALIDATION

## Principio

Una herramienta no está "soportada" porque su binario exista. Debe:

1. Ejecutarse sin shell y con argumentos tipados.
2. Devolver código de salida y stderr capturados.
3. Producir una salida interpretable.
4. Ser verificable por una segunda herramienta o por hash independiente.
5. Estar probada con un fixture conocido.

## Matriz de adaptadores

| Herramienta | Uso | Requisito | Verificación | Estado |
| :--- | :--- | :--- | :--- | :--- |
| `dd`/copia interna | RAW | — | Doble pasada de hash | Probado |
| `ewfacquire`/`ewfverify` | E01 | libewf | `ewfverify` | CI |
| `aff4imager` | AFF4 | aff4 tools | `aff4verify` si existe | No validado aquí |
| `mmls`, `fls`, `istat`, `icat`, `blkls`, `ils` | Disco | Sleuth Kit | Salida parseada | Parcial |
| `photorec` | Carving | TestDisk | Conteo de archivos | Parcial |
| `vol` | Memoria | Volatility 3 | JSON de plugins | No validado |
| `tshark` | Red | Wireshark | Campos JSON | Parcial |
| `adb` | Android | platform-tools | `adb devices` | No validado |
| `idevice_id`/`ideviceinfo`/`idevicebackup2` | iOS | libimobiledevice | Salida | No validado |
| `binwalk`, `strings`, `file` | Firmware | binwalk | Salida | Parcial |
| `hivexregedit`, `evtxdump`, `journalctl` | Artefactos | hivex/python-evtx | Salida | Parcial |
| `exiftool` | Metadatos | exiftool | Salida | Parcial |

## Reglas de reporting

- "Salida del plugin" ≠ "hallazgo".
- Un conteo de líneas no es un número de hallazgos.
- Un indicador no demuestra por sí solo una acción maliciosa.
- Si no se pudo verificar: `UNVERIFIED`.

## Comprobación local

```bash
./scripts/verify-forensic-tools.sh
```

El script informa qué falta y no instala nada.

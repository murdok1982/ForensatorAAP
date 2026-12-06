# INSTALLATION

## Requisitos

- Rust stable (probado con 1.100).
- Node.js 22.12+ y npm.
- Tauri 2 prerequisites: <https://v2.tauri.app/start/prerequisites/>

Linux (Debian/Kali/Ubuntu):

```bash
sudo apt install pkg-config libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libssl-dev patchelf
```

Windows: WebView2 + Build Tools de Visual Studio.
macOS: Xcode Command Line Tools.

## Instalación de la aplicación

```bash
git clone https://github.com/murdok1982/ForensatorAAP.git
cd ForensatorAAP
npm ci
npm run build
cargo build --release --manifest-path src-tauri/Cargo.toml
```

Para desarrollo:

```bash
npm run dev
cargo tauri dev --manifest-path src-tauri/Cargo.toml
```

## Primer arranque

No hay usuario ni contraseña por defecto. Si no existe un administrador activo,
la pantalla inicial solicita crear uno:

- usuario de 3–64 caracteres;
- nombre completo;
- contraseña de al menos 12 caracteres, con letras y números/símbolos;
- placa y agencia opcionales.

## Variables de entorno

| Variable | Uso |
| :--- | :--- |
| `FORENSATOR_DATA_DIR` | La define la app; contiene BD y raíz de escritura por defecto |
| `FORENSATOR_WRITE_ROOTS` | Lista de rutas adicionales autorizadas para escritura |
| `FORENSATOR_READ_ROOTS` | Si se define, restringe lecturas a esas raíces |
| `FORENSATOR_SIGNING_KEY` | Ruta a la semilla Ed25519 (permisos 0600) |
| `RUST_LOG` | Nivel de logging (`info`, `debug`) |

La base de datos se crea en el directorio de datos de la plataforma, no en el
repositorio.

## Herramientas forenses opcionales

Instale solo las que necesite. La app falla con error explícito si falta una
herramienta requerida por la operación elegida.

```bash
sudo apt install sleuthkit dc3dd ewf-tools afflib-tools testdisk \
  tshark binwalk adb hivex
python3 -m pip install volatility3 python-evtx
```

Verificación: `./scripts/verify-forensic-tools.sh`.

## Solución de problemas

- **`pkg-config` no encontrado**: instale `pkg-config` y las librerías `-dev`.
- **WebKit no encontrado**: instale `libwebkit2gtk-4.1-dev`.
- **E01 no disponible**: instale `ewf-tools`; no se genera un RAW con extensión E01.
- **AFF4 UNVERIFIED**: normal si no existe un verificador AFF4; el estado se informa.
- **Permiso de escritura denegado**: configure `FORENSATOR_WRITE_ROOTS` o use el
  directorio de datos de la app.
- **Fuera de Tauri**: la UI muestra un error; no hay modo mock.

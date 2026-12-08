<!-- MRDK-README-NOTICE -->
> **MuRDoK · Aviso comercial** — Licencia detectada: **Apache-2.0**.  
> Para licencias comerciales, soporte, despliegue privado o autorización: **gustavolobatoclara@gmail.com** · **+34 744 641 369**.  
> La licencia Apache-2.0 permite uso comercial con sus condiciones; este aviso ofrece contacto para aportaciones, soporte y servicios.  
> Este aviso no sustituye la licencia del repositorio ni los derechos de terceros.

---

# ForensatorAAP 2.0

Estación de trabajo local para adquisición, preservación y análisis de evidencia
digital. El objetivo del proyecto es que cada operación sea **reproducible,
verificable y auditable**, no que lo parezca.

> **Aviso:** ForensatorAAP no está certificado, homologado ni declarado
> "court admissible" por ningún organismo. No se ha sometido a una evaluación
> independiente. La correspondencia con ISO/IEC 27037/27041/27042/27043,
> NIST SP 800-86/101 o guías SWGDE se documenta como **informativa** en
> [`docs/COMPLIANCE_MATRIX.md`](docs/COMPLIANCE_MATRIX.md).

## Estado real del proyecto

| Área | Estado |
|---|---|
| Núcleo de integridad (hashes, manifiestos, firmas Ed25519) | Implementado y probado |
| Cadena de custodia encadenada y append-only | Implementado y probado |
| Ciclo de vida de evidencia | Implementado; transiciones validadas |
| RBAC y acceso por caso | Implementado en backend |
| Bootstrap de administrador sin credenciales por defecto | Implementado |
| Adquisición RAW con verificación independiente | Implementado y probado |
| Adquisición E01 real | Implementado con `ewfacquire`/`ewfverify`; requiere herramientas |
| Adquisición AFF4 | Implementado con `aff4imager`; verificación según herramienta disponible |
| Informes con manifiesto separado | Implementado |
| Análisis de disco, memoria, móvil, red, firmware, artefactos | Adaptadores existentes; validación depende de herramientas y plataformas |
| Cifrado de la base de datos en reposo | **No implementado** |
| Asistente de inteligencia local | **No implementado** |

Las capacidades no implementadas no se muestran como disponibles en la interfaz.

## Principios de diseño

1. La evidencia original no se modifica ni se sobrescribe.
2. Una verificación compara valores independientes; nunca un hash consigo mismo.
3. Un resultado no verificable se registra como `UNVERIFIED`, no como éxito.
4. Toda operación sensible exige autorización de rol **y** pertenencia al caso.
5. Las herramientas externas se ejecutan sin shell, con argumentos tipados,
   timeout y límite de salida.
6. La cadena de custodia es *tamper-evident*, no "blockchain" ni almacenamiento
   inmutable. SQLite puede ser reescrito por un atacante local con permisos de
   escritura; los manifiestos firmados permiten detectar y anclar alteraciones.

## Arquitectura

```text
core/                      Núcleo sin GUI (testeable sin Tauri)
  hash.rs                  SHA-256/SHA-512/MD5 en streaming
  canonical.rs             JSON canónico determinista
  custody.rs               Cadena de custodia encadenada
  lifecycle.rs             Máquina de estados de evidencia
  rbac.rs                  Roles y permisos
  path.rs                  Política de rutas y allowlists
  process.rs               Ejecución controlada de herramientas
  manifest.rs              Manifiesto de adquisición
  signing.rs               Ed25519 (claves 0600, sin texto plano en BD)

src-tauri/                 Aplicación Tauri 2 + Rust
  migrations/              Migraciones versionadas (SQLx)
  src/acquisition/         Adaptadores RAW/E01/AFF4, detección de disco de sistema
  src/commands/            Comandos Tauri con autorización por caso
  src/custody/             Persistencia de cadenas y auditoría
  src/forensic/            Adaptadores de análisis

src/                       React 18 + TypeScript + Vite + Tailwind
```

La base de datos se crea en el directorio de datos de la aplicación, no en el
repositorio ni en el directorio de trabajo.

## Instalación

Requisitos:

- Rust stable y `cargo`.
- Node.js 22.12+ y npm.
- Linux: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`,
  `librsvg2-dev`, `libssl-dev`, `patchelf`, `pkg-config`.
- Windows/macOS: dependencias de Tauri 2 para la plataforma.

```bash
npm ci
npm run build
cargo build --manifest-path src-tauri/Cargo.toml
```

Desarrollo:

```bash
npm run dev
cargo tauri dev --manifest-path src-tauri/Cargo.toml
```

Las instrucciones detalladas están en [`docs/INSTALLATION.md`](docs/INSTALLATION.md).

### Primer arranque

No existe un usuario `admin` con contraseña conocida. Al arrancar sin ningún
administrador activo, la aplicación muestra el alta del primer administrador.
La contraseña debe tener al menos 12 caracteres y combinar letras con números o
símbolos.

## Rutas y permisos

- Las **escrituras** solo se permiten en el directorio de datos de la app y en
  las rutas declaradas en `FORENSATOR_WRITE_ROOTS` (lista de rutas del sistema).
- Las **lecturas** se canonicalizan; los artefactos sensibles (SAM, SYSTEM,
  `/etc/shadow`, etc.) requieren el permiso `ACQUIRE_SENSITIVE_EVIDENCE` y no se
  bloquean de forma indiscriminada.
- La detección del disco del sistema es dinámica (dispositivo raíz montado), no
  basada en nombres como `/dev/sda` o `PhysicalDrive0`.

## Firma de manifiestos

Opcional, mediante una clave Ed25519:

```bash
export FORENSATOR_SIGNING_KEY=/ruta/segura/operator.ed25519
```

La clave privada se guarda como semilla hexadecimal con permisos `0600` y nunca
se almacena en el repositorio ni en la base de datos. Si la clave no está
configurada, los manifiestos se generan sin firma y la interfaz lo indica.

## Verificación

```bash
# Núcleo (no requiere Tauri ni librerías GUI)
cargo test --manifest-path core/Cargo.toml

# Backend: migraciones, FK, cadena de custodia, adquisición RAW
cargo test --manifest-path src-tauri/Cargo.toml --all-targets

# Frontend
npm run lint
npm test
npm run build
```

Resultados de referencia en esta estación (Linux, Rust 1.100, Node 22.22):

- `core`: 45 tests OK.
- `src-tauri`: 7 tests (2 PDF + 5 integración) OK.
- `frontend`: 5 tests OK, ESLint sin warnings, build de producción OK.

Estos resultados corresponden al entorno indicado; no se extrapolan a otras
plataformas sin ejecutar la misma suite allí.

## Herramientas externas

ForensatorAAP no instala herramientas silenciosamente. Cada adaptador declara
sus requisitos y falla con un error explícito si la herramienta no está
disponible. Consulte:

- [`docs/forensic-tools.md`](docs/forensic-tools.md)
- [`docs/TOOL_VALIDATION.md`](docs/TOOL_VALIDATION.md)
- `scripts/verify-forensic-tools.sh`

## Seguridad

- Sesiones con caducidad de 8 horas, revocables y almacenadas como SHA-256.
- Bloqueo tras 5 intentos fallidos en 15 minutos; los intentos se registran con
  `await` y se serializan para evitar carreras.
- RBAC: `ADMINISTRATOR`, `SUPERVISOR`, `EXAMINER`, `ANALYST`, `AUDITOR`,
  `READ_ONLY`.
- Borrado lógico con retención legal; no hay hard delete de casos, evidencias ni
  eventos de custodia.
- Consultas parametrizadas en las rutas principales.
- CSP restrictiva en Tauri.

Vulnerabilidades y limitaciones conocidas: [`docs/SECURITY.md`](docs/SECURITY.md)
y [`.factory/SECURITY_AUDIT.md`](.factory/SECURITY_AUDIT.md).

## Limitaciones conocidas

- SQLite no está cifrado en reposo.
- No hay integración con keychain/TPM.
- La cadena de custodia es tamper-evident, no tamper-proof.
- El análisis de memoria requiere Volatility 3 y un perfil compatible.
- La extracción móvil es lógica, no física.
- Los parsers de artefactos no están validados contra todos los datasets.
- No hay soporte multiplataforma declarado hasta ejecutar la suite en cada SO.
- Los contadores de plugins no son hallazgos confirmados.

Lista completa: [`docs/LIMITATIONS.md`](docs/LIMITATIONS.md).

## Documentación

- [Instalación](docs/INSTALLATION.md)
- [Seguridad](docs/SECURITY.md)
- [Ciclo de vida de evidencia](docs/EVIDENCE_LIFECYCLE.md)
- [Cadena de custodia](docs/CHAIN_OF_CUSTODY.md)
- [Métodos de adquisición](docs/ACQUISITION_METHODS.md)
- [Validación de herramientas](docs/TOOL_VALIDATION.md)
- [Pruebas](docs/TESTING.md)
- [Limitaciones](docs/LIMITATIONS.md)
- [Privacidad](docs/PRIVACY.md)
- [Contribución](docs/CONTRIBUTING.md)
- [Matriz de correspondencia normativa (informativa)](docs/COMPLIANCE_MATRIX.md)
- [Gobierno SDD](.factory/)

## Uso autorizado

Esta herramienta está destinada exclusivamente a investigaciones autorizadas,
respuesta a incidentes y análisis defensivo. El operador es responsable del
alcance, las autorizaciones y la cadena de custodia física.

## Licencia

Apache License 2.0. Consulte [`LICENSE`](LICENSE).

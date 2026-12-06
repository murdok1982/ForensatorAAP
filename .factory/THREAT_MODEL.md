# THREAT MODEL

## Activos

1. Evidencia original y copias de trabajo.
2. Hashes, manifiestos y firmas.
3. Cadena de custodia y auditoría.
4. Credenciales y clave privada de firma.
5. Informes y datos personales derivados.

## Adversarios

| Adversario | Capacidad | Objetivo |
| :--- | :--- | :--- |
| Usuario autenticado curioso | Acceso a la app | Ver casos/evidencias ajenas |
| Operador malicioso | Acceso físico y BD | Alterar custodia o resultados |
| Malware local | Escritura en disco | Modificar evidencia o binarios |
| Herramienta comprometida | Ejecución como usuario | Salida maliciosa, exfiltración |
| Atacante de cadena de suministro | Dependencias | Ejecución en build/dev |

## Amenazas y mitigaciones

| Amenaza | Mitigación | Residual |
| :--- | :--- | :--- |
| IDOR entre casos | RBAC + `case_members` + filtro en SQL | Admin global por diseño |
| Fuerza bruta | Bloqueo 5/15, mutex, `await` | Sin MFA |
| Token robado del renderer | Token en memoria, 8 h, revocable | XSS en renderer |
| Path traversal | Canonicalización + roots + rechazo `..` | TOCTOU (VULN-010) |
| Symlink en destino | `symlink_metadata` + rechazo | Enlaces en ancestros ya canonicalizados |
| Shell injection | Sin shell; args tipados | Argumentos aceptados por la herramienta |
| Imagen falsa E01 | Adaptador ewf + verificación | Herramienta comprometida |
| Hash tautológico | Doble lectura/digest independiente | Origen cambiante (se marca limitación) |
| Alteración de custodia en SQLite | Triggers + hash chain + manifiesto firmado | Reescritura total de BD (tamper-evident) |
| Robo de clave privada | 0600, fuera de BD/repo | Sin keychain/TPM |
| Salida masiva de herramienta | Límite de bytes | Herramienta que ignora límites del SO |
| Fuga por nube | Sin telemetría ni red saliente | Actualizaciones/dependencias |

## Supuestos

- El SO y el binario de la app no están comprometidos.
- El operador tiene autorización legal para la adquisición.
- La evidencia física se preserva fuera del software.

# RELEASE CHECKLIST

## Código y build

- [x] `cargo fmt --check` (core y src-tauri)
- [x] `cargo clippy --all-targets -- -D warnings`
- [x] `cargo test` (core + backend)
- [x] `npm run lint`
- [x] `npm test`
- [x] `npm run build`
- [ ] Build Tauri empaquetado en Linux/Windows/macOS con artefactos verificados
- [ ] Instalación limpia en cada SO

## Seguridad

- [x] 0 CRITICAL/HIGH abiertos en `SECURITY_AUDIT.md`
- [x] Sin credenciales por defecto
- [x] Sesiones hasheadas y revocables
- [x] Autorización por caso verificada
- [x] `npm audit --omit=dev` limpio
- [x] `cargo audit` ejecutado (0 HIGH/CRITICAL; 1 MEDIUM ignorado y documentado)
- [ ] Clave de firma custodiada y probada en un entorno real

## Integridad forense

- [x] Hash independiente en RAW
- [x] E01 no se simula; depende de libewf
- [x] AFF4 no se simula; `UNVERIFIED` sin verificador
- [x] Manifiesto separado en informes
- [x] Cadena append-only y verificación de alteraciones
- [ ] Firma por evento
- [ ] Anclaje externo
- [ ] Fixtures con hashes conocidos por módulo

## Documentación

- [x] README sin afirmaciones de certificación
- [x] Instalación, seguridad, ciclo de vida, custodia, adquisición, pruebas,
      limitaciones, privacidad, contribución y matriz normativa
- [x] Licencia Apache-2.0
- [ ] Revisión legal de la licencia y del uso previsto

## Operación

- [ ] Procedimiento de respuesta ante cadena de custodia alterada
- [ ] Backup/restore probado
- [ ] Rotación de claves documentada y ejecutada
- [ ] Formación del operador

**Estado:** Release candidate de Iteration 1, no producto final certificado.

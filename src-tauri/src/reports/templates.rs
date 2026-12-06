pub fn technical_report_template() -> String {
    r#"<!DOCTYPE html>
<html lang="es">
<head>
    <meta charset="UTF-8">
    <title>Informe Técnico Forense - {{case_number}}</title>
    <style>
        body { font-family: 'Segoe UI', Arial, sans-serif; margin: 40px; color: #333; }
        .cover { text-align: center; padding: 100px 0; border-bottom: 3px solid #1a237e; }
        .cover h1 { color: #1a237e; font-size: 28px; }
        .cover h2 { color: #455a64; font-size: 18px; }
        .cover .case-info { margin-top: 40px; text-align: left; max-width: 500px; margin-left: auto; margin-right: auto; }
        .cover .case-info table { width: 100%; border-collapse: collapse; }
        .cover .case-info td { padding: 8px; border-bottom: 1px solid #e0e0e0; }
        .cover .case-info td:first-child { font-weight: bold; width: 40%; }
        .section { margin-top: 40px; page-break-before: always; }
        .section h2 { color: #1a237e; border-bottom: 2px solid #1a237e; padding-bottom: 8px; }
        .section h3 { color: #37474f; }
        table.data { width: 100%; border-collapse: collapse; margin: 16px 0; }
        table.data th, table.data td { border: 1px solid #cfd8dc; padding: 8px; text-align: left; }
        table.data th { background-color: #e8eaf6; color: #1a237e; }
        .hash { font-family: 'Consolas', monospace; font-size: 12px; background: #f5f5f5; padding: 4px 8px; word-break: break-all; }
        .custody-chain { margin: 16px 0; }
        .custody-record { border-left: 3px solid #1a237e; padding: 8px 16px; margin: 8px 0; background: #fafafa; }
        .finding { padding: 8px; margin: 4px 0; border-radius: 4px; }
        .finding.critical { background: #ffebee; border-left: 4px solid #c62828; }
        .finding.high { background: #fff3e0; border-left: 4px solid #e65100; }
        .finding.medium { background: #fff8e1; border-left: 4px solid #f9a825; }
        .finding.low { background: #e8f5e9; border-left: 4px solid #2e7d32; }
        .finding.info { background: #e3f2fd; border-left: 4px solid #1565c0; }
        .footer { margin-top: 60px; padding-top: 16px; border-top: 1px solid #cfd8dc; font-size: 12px; color: #78909c; }
        .report-hash { margin-top: 20px; padding: 16px; background: #e8eaf6; border-radius: 4px; }
    </style>
</head>
<body>
    <div class="cover">
        <h1>INFORME TÉCNICO FORENSE DIGITAL</h1>
        <h2>{{title}}</h2>
        <div class="case-info">
            <table>
                <tr><td>Número de Caso:</td><td>{{case_number}}</td></tr>
                <tr><td>Examinador:</td><td>{{examiner_name}}</td></tr>
                <tr><td>Agencia:</td><td>{{agency}}</td></tr>
                <tr><td>Fecha de Creación:</td><td>{{created_at}}</td></tr>
                <tr><td>Fecha del Informe:</td><td>{{report_date}}</td></tr>
                <tr><td>Estado:</td><td>{{status}}</td></tr>
                <tr><td>Prioridad:</td><td>{{priority}}</td></tr>
            </table>
        </div>
    </div>

    <div class="section">
        <h2>1. Resumen Ejecutivo</h2>
        <p>{{executive_summary}}</p>
    </div>

    <div class="section">
        <h2>2. Evidencias</h2>
        {{#each evidences}}
        <h3>2.{{add @index 1}}. {{this.description}}</h3>
        <table class="data">
            <tr><th>Propiedad</th><th>Valor</th></tr>
            <tr><td>Tipo</td><td>{{this.source_type}}</td></tr>
            <tr><td>Método de Adquisición</td><td>{{this.acquisition_method}}</td></tr>
            <tr><td>Tamaño</td><td>{{this.size_bytes}} bytes</td></tr>
            <tr><td>SHA-256</td><td class="hash">{{this.sha256_hash}}</td></tr>
            <tr><td>MD5</td><td class="hash">{{this.md5_hash}}</td></tr>
            <tr><td>Fecha de Adquisición</td><td>{{this.acquired_at}}</td></tr>
        </table>
        {{/each}}
    </div>

    <div class="section">
        <h2>3. Cadena de Custodia</h2>
        <div class="custody-chain">
            {{#each custody_records}}
            <div class="custody-record">
                <strong>{{this.action}}</strong> — {{this.timestamp}}<br>
                Actor: {{this.actor_id}}<br>
                {{#if this.location}}Ubicación: {{this.location}}<br>{{/if}}
                {{#if this.notes}}Notas: {{this.notes}}<br>{{/if}}
                <span class="hash">Hash: {{this.current_hash}}</span>
            </div>
            {{/each}}
        </div>
    </div>

    <div class="section">
        <h2>4. Análisis y Hallazgos</h2>
        {{#each analyses}}
        <h3>4.{{add @index 1}}. Módulo: {{this.module}}</h3>
        <p>Estado: <strong>{{this.status}}</strong></p>
        <p>{{this.report_excerpt}}</p>
        {{#if this.findings}}
        <h4>Hallazgos:</h4>
        {{#each this.findings}}
        <div class="finding {{this.severity}}">
            <strong>[{{this.severity}}]</strong> {{this.description}}
        </div>
        {{/each}}
        {{/if}}
        {{/each}}
    </div>

    <div class="section">
        <h2>5. Conclusiones</h2>
        <p>{{conclusions}}</p>
    </div>

    <div class="section">
        <h2>6. Limitaciones y Estado del Documento</h2>
        <p><strong>Versión del informe:</strong> {{report_version}}</p>
        <p><strong>Estado:</strong> {{report_status}}</p>
        <p>{{limitations}}</p>
        <p>Los hashes finales de este informe y de sus artefactos se registran en un manifiesto de integridad separado, firmado cuando hay una clave configurada. Un documento no puede contener su propio hash definitivo.</p>
    </div>

    <div class="footer">
        <p>Generado por ForensatorAAP | {{report_date}}</p>
        <p>Este documento distingue hechos verificados, observaciones, inferencias e hipótesis. No constituye por sí mismo una certificación ni una declaración de admisibilidad judicial.</p>
    </div>
</body>
</html>"#.to_string()
}

pub fn executive_report_template() -> String {
    r#"<!DOCTYPE html>
<html lang="es">
<head>
    <meta charset="UTF-8">
    <title>Informe Ejecutivo - {{case_number}}</title>
    <style>
        body { font-family: 'Segoe UI', Arial, sans-serif; margin: 40px; color: #333; }
        .cover { text-align: center; padding: 120px 0; border-bottom: 3px solid #b71c1c; }
        .cover h1 { color: #b71c1c; font-size: 32px; }
        .cover h2 { color: #455a64; font-size: 20px; }
        .section { margin-top: 40px; }
        .section h2 { color: #b71c1c; border-bottom: 2px solid #b71c1c; padding-bottom: 8px; }
        table.summary { width: 100%; border-collapse: collapse; margin: 16px 0; }
        table.summary th, table.summary td { border: 1px solid #cfd8dc; padding: 10px; }
        table.summary th { background-color: #ffebee; }
        .footer { margin-top: 60px; padding-top: 16px; border-top: 1px solid #cfd8dc; font-size: 12px; color: #78909c; }
    </style>
</head>
<body>
    <div class="cover">
        <h1>INFORME EJECUTIVO FORENSE</h1>
        <h2>{{title}}</h2>
        <p>Caso: {{case_number}} | Examinador: {{examiner_name}}</p>
        <p>Fecha: {{report_date}}</p>
    </div>

    <div class="section">
        <h2>1. Resumen del Caso</h2>
        <p>{{executive_summary}}</p>
    </div>

    <div class="section">
        <h2>2. Resumen de Evidencias</h2>
        <table class="summary">
            <tr><th>#</th><th>Tipo</th><th>Descripción</th><th>Estado</th></tr>
            {{#each evidences}}
            <tr>
                <td>{{this.item_number}}</td>
                <td>{{this.source_type}}</td>
                <td>{{this.description}}</td>
                <td>{{this.acquisition_method}}</td>
            </tr>
            {{/each}}
        </table>
    </div>

    <div class="section">
        <h2>3. Hallazgos Principales</h2>
        {{#each analyses}}
        <p><strong>{{this.module}}:</strong> {{this.report_excerpt}}</p>
        {{/each}}
    </div>

    <div class="section">
        <h2>4. Conclusiones</h2>
        <p>{{conclusions}}</p>
    </div>

    <div class="section">
        <h2>5. Limitaciones y Estado del Documento</h2>
        <p><strong>Versión:</strong> {{report_version}} | <strong>Estado:</strong> {{report_status}}</p>
        <p>{{limitations}}</p>
        <p>La integridad de este informe se verifica mediante un manifiesto separado.</p>
    </div>

    <div class="footer">
        <p>Generado por ForensatorAAP | {{report_date}}</p>
        <p>Documento de apoyo a la investigación; no constituye una certificación oficial.</p>
    </div>
</body>
</html>"#.to_string()
}

pub fn register_helpers<'reg: 'rc, 'rc>(hbs: &'rc mut handlebars::Handlebars<'reg>) {
    hbs.register_helper(
        "add",
        Box::new(
            |h: &handlebars::Helper<'_>,
             _: &handlebars::Handlebars<'_>,
             _: &handlebars::Context,
             _: &mut handlebars::RenderContext<'_, '_>,
             out: &mut dyn handlebars::Output|
             -> handlebars::HelperResult {
                let a = h.param(0).and_then(|v| v.value().as_u64()).unwrap_or(0);
                let b = h.param(1).and_then(|v| v.value().as_u64()).unwrap_or(0);
                out.write(&(a + b).to_string())?;
                Ok(())
            },
        ),
    );
}

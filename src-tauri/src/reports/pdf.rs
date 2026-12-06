//! Minimal, dependency-free PDF writer for forensic reports.
//!
//! The previous implementation used `printpdf`, which pulled `lopdf` and
//! `quick-xml` versions with published vulnerabilities. Report PDFs only need
//! paginated text, so this module emits a small PDF 1.4 document directly.
//! No external process, font file or network access is involved.

use std::io::Write;

use serde_json::Value;

use crate::error::{ForensatorError, Result};

const PAGE_WIDTH: f32 = 595.0;
const PAGE_HEIGHT: f32 = 842.0;
const MARGIN_LEFT: f32 = 50.0;
const START_Y: f32 = 800.0;
const LINE_HEIGHT: f32 = 14.0;
const LINES_PER_PAGE: usize = 54;

pub async fn generate_pdf_report(template_data: &Value, output_path: &str) -> Result<String> {
    let lines = build_lines(template_data);
    let bytes = render_pdf(&lines)?;
    let mut file = std::fs::File::create(output_path)
        .map_err(|e| ForensatorError::Report(format!("No se pudo crear el PDF: {e}")))?;
    file.write_all(&bytes)
        .map_err(|e| ForensatorError::Report(format!("No se pudo escribir el PDF: {e}")))?;
    file.sync_all()
        .map_err(|e| ForensatorError::Report(format!("No se pudo sincronizar el PDF: {e}")))?;
    Ok(output_path.to_string())
}

fn text(value: &Value, key: &str, fallback: &str) -> String {
    value
        .get(key)
        .and_then(|item| item.as_str())
        .unwrap_or(fallback)
        .to_string()
}

fn build_lines(data: &Value) -> Vec<String> {
    let mut lines = Vec::new();
    lines.push("INFORME FORENSE DIGITAL".to_string());
    lines.push(String::new());
    lines.push(format!("Caso: {}", text(data, "case_number", "N/A")));
    lines.push(format!("Titulo: {}", text(data, "title", "N/A")));
    lines.push(format!(
        "Examinador: {}",
        text(data, "examiner_name", "N/A")
    ));
    lines.push(format!("Agencia: {}", text(data, "agency", "N/A")));
    lines.push(format!(
        "Fecha de creacion: {}",
        text(data, "created_at", "N/A")
    ));
    lines.push(format!(
        "Fecha del informe: {}",
        text(data, "report_date", "N/A")
    ));
    lines.push(format!("Estado del caso: {}", text(data, "status", "N/A")));
    lines.push(format!(
        "Estado del documento: {}",
        text(data, "report_status", "DRAFT")
    ));
    lines.push(format!("Version: {}", text(data, "report_version", "1.0")));
    lines.push(String::new());

    lines.push("1. RESUMEN".to_string());
    for line in wrap(&text(data, "executive_summary", "Sin resumen."), 92) {
        lines.push(line);
    }
    lines.push(String::new());

    lines.push("2. EVIDENCIAS".to_string());
    if let Some(evidences) = data.get("evidences").and_then(|value| value.as_array()) {
        for evidence in evidences {
            let item = text(evidence, "item_number", "ITEM");
            let description = text(evidence, "description", "sin descripcion");
            let status = text(evidence, "verification_status", "UNVERIFIED");
            lines.push(format!(
                "{} | {} | verificacion: {}",
                item, description, status
            ));
            if let Some(hash) = evidence.get("sha256_hash").and_then(|value| value.as_str()) {
                lines.push(format!("  SHA-256: {hash}"));
            }
        }
    } else {
        lines.push("Sin evidencias registradas.".to_string());
    }
    lines.push(String::new());

    lines.push("3. CADENA DE CUSTODIA".to_string());
    if let Some(records) = data
        .get("custody_records")
        .and_then(|value| value.as_array())
    {
        for record in records.iter().take(80) {
            lines.push(format!(
                "{} | {} | {}",
                text(record, "timestamp", "N/A"),
                text(record, "action", "N/A"),
                text(record, "actor_id", "N/A")
            ));
        }
    } else {
        lines.push("Sin eventos de custodia.".to_string());
    }
    lines.push(String::new());

    lines.push("4. ANALISIS".to_string());
    if let Some(analyses) = data.get("analyses").and_then(|value| value.as_array()) {
        for analysis in analyses {
            lines.push(format!(
                "{} | {} | {}",
                text(analysis, "module", "N/A"),
                text(analysis, "status", "N/A"),
                text(analysis, "report_excerpt", "")
            ));
        }
    } else {
        lines.push("Sin analisis registrados.".to_string());
    }
    lines.push(String::new());

    lines.push("5. CONCLUSIONES".to_string());
    for line in wrap(&text(data, "conclusions", "Sin conclusiones."), 92) {
        lines.push(line);
    }
    lines.push(String::new());

    lines.push("6. LIMITACIONES".to_string());
    for line in wrap(
        &text(data, "limitations", "Sin limitaciones declaradas."),
        92,
    ) {
        lines.push(line);
    }
    lines.push(String::new());
    lines.push(
        "La integridad de este documento se verifica con el manifiesto separado.".to_string(),
    );
    lines
}

fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut result = Vec::new();
    for paragraph in text.lines() {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            if current.is_empty() {
                current.push_str(word);
            } else if current.chars().count() + 1 + word.chars().count() <= width {
                current.push(' ');
                current.push_str(word);
            } else {
                result.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            result.push(current);
        }
    }
    if result.is_empty() {
        result.push(String::new());
    }
    result
}

fn render_pdf(lines: &[String]) -> Result<Vec<u8>> {
    let pages: Vec<&[String]> = if lines.is_empty() {
        vec![&[]]
    } else {
        lines.chunks(LINES_PER_PAGE).collect()
    };

    // Object layout: 1 catalog, 2 pages, 3 font, then page/content pairs.
    let mut objects: Vec<Vec<u8>> = vec![Vec::new(); 3 + pages.len() * 2];

    let mut kids = String::new();
    for (index, _) in pages.iter().enumerate() {
        let page_object = 4 + index * 2;
        kids.push_str(&format!("{page_object} 0 R "));
    }

    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    objects[1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        kids.trim_end(),
        pages.len()
    )
    .into_bytes();
    objects[2] =
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec();

    for (index, page_lines) in pages.iter().enumerate() {
        let content_object = 5 + index * 2;
        let page_object = 4 + index * 2;

        let mut content = String::new();
        content.push_str("BT\n/F1 10 Tf\n");
        content.push_str(&format!(
            "1 0 0 1 {MARGIN_LEFT} {START_Y} Tm\n{LINE_HEIGHT} TL\n"
        ));
        for line in page_lines.iter() {
            content.push('(');
            content.push_str(&escape_pdf_text(line));
            content.push_str(") Tj\nT*\n");
        }
        content.push_str("ET\n");
        let content_bytes = content.into_bytes();

        objects[page_object - 1] = format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_WIDTH} {PAGE_HEIGHT}] /Resources << /Font << /F1 3 0 R >> >> /Contents {content_object} 0 R >>"
        )
        .into_bytes();
        let mut stream = format!("<< /Length {} >>\nstream\n", content_bytes.len()).into_bytes();
        stream.extend_from_slice(&content_bytes);
        stream.extend_from_slice(b"endstream");
        objects[content_object - 1] = stream;
    }

    let mut output: Vec<u8> = Vec::new();
    output.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");
    let mut offsets = Vec::with_capacity(objects.len() + 1);
    offsets.push(0usize);
    for (index, object) in objects.iter().enumerate() {
        offsets.push(output.len());
        output.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        output.extend_from_slice(object);
        output.extend_from_slice(b"\nendobj\n");
    }

    let xref_offset = output.len();
    output.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
    output.extend_from_slice(b"0000000000 65535 f \n");
    for offset in offsets.iter().skip(1) {
        output.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    output.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{}\n%%EOF\n",
            objects.len() + 1,
            xref_offset
        )
        .as_bytes(),
    );
    Ok(output)
}

fn escape_pdf_text(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    for character in input.chars() {
        match character {
            '\\' => output.push_str("\\\\"),
            '(' => output.push_str("\\("),
            ')' => output.push_str("\\)"),
            '\r' => output.push(' '),
            '\n' => output.push(' '),
            c if (c as u32) <= 0xFF => output.push(c),
            _ => output.push('?'),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pdf_contains_valid_structure() {
        let data = json!({
            "case_number": "CASE-1",
            "title": "Caso de prueba",
            "examiner_name": "Examiner",
            "agency": "Lab",
            "created_at": "2026-01-01",
            "report_date": "2026-01-02",
            "status": "open",
            "report_status": "DRAFT",
            "report_version": "1.0",
            "executive_summary": "Resumen",
            "conclusions": "Conclusion",
            "limitations": "Limitacion",
        });
        let lines = build_lines(&data);
        let bytes = render_pdf(&lines).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("/Type /Catalog"));
        assert!(text.contains("CASE-1"));
        assert!(text.ends_with("%%EOF\n"));
    }

    #[test]
    fn parentheses_are_escaped() {
        assert_eq!(escape_pdf_text("a(b)c\\d"), "a\\(b\\)c\\\\d");
    }
}

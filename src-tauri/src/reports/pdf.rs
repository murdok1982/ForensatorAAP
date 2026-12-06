use printpdf::*;
use serde_json::Value;
use std::fs::File;
use std::io::BufWriter;

use crate::error::{ForensatorError, Result};

const PAGE_WIDTH: f32 = 210.0;
const PAGE_HEIGHT: f32 = 297.0;
const MARGIN_LEFT: f32 = 20.0;
const MARGIN_RIGHT: f32 = 20.0;
const USABLE_WIDTH: f32 = PAGE_WIDTH - MARGIN_LEFT - MARGIN_RIGHT;
const MIN_Y: f32 = 20.0;
const HEADER_HEIGHT: f32 = 8.0;
const ROW_HEIGHT: f32 = 6.0;

pub async fn generate_pdf_report(template_data: &Value, output_path: &str) -> Result<String> {
    let (doc, page1, layer1) = PdfDocument::new(
        "ForensatorAAP Forensic Report",
        Mm(PAGE_WIDTH),
        Mm(PAGE_HEIGHT),
        "Layer 1",
    );

    let mut current_layer = doc.get_page(page1).get_layer(layer1);
    let font = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| ForensatorError::Report(format!("Font error: {}", e)))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| ForensatorError::Report(format!("Font error: {}", e)))?;

    let mut y_pos: f32 = 280.0;

    let title = template_data["title"].as_str().unwrap_or("Informe Forense");
    let case_number = template_data["case_number"].as_str().unwrap_or("N/A");
    let examiner = template_data["examiner_name"].as_str().unwrap_or("N/A");
    let report_date = template_data["report_date"].as_str().unwrap_or("N/A");

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    current_layer.use_text(title, 22.0, Mm(MARGIN_LEFT), Mm(y_pos), &font_bold);
    y_pos -= 15.0;

    current_layer.use_text(
        "Informe Tecnico Forense Digital",
        14.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font,
    );
    y_pos -= 20.0;

    let line = Line {
        points: vec![
            (Point::new(Mm(MARGIN_LEFT), Mm(y_pos)), false),
            (Point::new(Mm(PAGE_WIDTH - MARGIN_RIGHT), Mm(y_pos)), false),
        ],
        is_closed: false,
    };
    current_layer.set_outline_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    current_layer.set_outline_thickness(10.0);
    current_layer.add_line(line);
    y_pos -= 15.0;

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    let info_lines = [
        format!("Numero de Caso: {}", case_number),
        format!("Examinador: {}", examiner),
        format!("Fecha del Informe: {}", report_date),
    ];

    for info_line in &info_lines {
        current_layer.use_text(info_line, 11.0, Mm(MARGIN_LEFT), Mm(y_pos), &font);
        y_pos -= 8.0;
    }

    y_pos -= 10.0;
    y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 30.0);
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    current_layer.use_text(
        "1. Resumen Ejecutivo",
        14.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font_bold,
    );
    y_pos -= 10.0;

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    let summary = template_data["executive_summary"]
        .as_str()
        .unwrap_or("Sin resumen disponible.");

    for text_line in wrap_text(summary, 80) {
        y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 6.0);
        current_layer.use_text(&text_line, 10.0, Mm(MARGIN_LEFT), Mm(y_pos), &font);
        y_pos -= 6.0;
    }

    y_pos -= 10.0;
    y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 30.0);
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    current_layer.use_text(
        "2. Evidencias",
        14.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font_bold,
    );
    y_pos -= 10.0;

    if let Some(evidences) = template_data["evidences"].as_array() {
        if !evidences.is_empty() {
            let ev_col_widths: [f32; 5] = [12.0, 25.0, 55.0, 55.0, 23.0];
            let ev_headers = ["Item", "Tipo", "Descripcion", "Hash SHA-256", "Tamano"];

            y_pos = ensure_space(
                &doc,
                &mut current_layer,
                &font,
                y_pos,
                HEADER_HEIGHT + ROW_HEIGHT + 5.0,
            );
            y_pos = draw_table_header(
                &mut current_layer,
                &font_bold,
                y_pos,
                &ev_headers,
                &ev_col_widths,
            );

            for (i, ev) in evidences.iter().enumerate() {
                let item_num = format!("{}", i + 1);
                let src_type = ev["source_type"].as_str().unwrap_or("N/A").to_string();
                let desc = ev["description"]
                    .as_str()
                    .unwrap_or("Sin descripcion")
                    .to_string();
                let sha = ev["sha256_hash"].as_str().unwrap_or("N/A").to_string();
                let size = format_size(ev["size_bytes"].as_i64());

                let row_data = [item_num, src_type, desc, sha, size];
                y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, ROW_HEIGHT + 2.0);
                y_pos = draw_table_row(
                    &mut current_layer,
                    &font,
                    y_pos,
                    &row_data,
                    &ev_col_widths,
                    i % 2 == 0,
                );
            }
        }
    }

    y_pos -= 10.0;
    y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 30.0);
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    current_layer.use_text(
        "3. Analisis y Hallazgos",
        14.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font_bold,
    );
    y_pos -= 10.0;

    if let Some(analyses) = template_data["analyses"].as_array() {
        if !analyses.is_empty() {
            let an_col_widths: [f32; 3] = [35.0, 25.0, 110.0];
            let an_headers = ["Modulo", "Severidad", "Hallazgo"];

            y_pos = ensure_space(
                &doc,
                &mut current_layer,
                &font,
                y_pos,
                HEADER_HEIGHT + ROW_HEIGHT + 5.0,
            );
            y_pos = draw_table_header(
                &mut current_layer,
                &font_bold,
                y_pos,
                &an_headers,
                &an_col_widths,
            );

            for (i, an) in analyses.iter().enumerate() {
                let module = an["module"].as_str().unwrap_or("N/A").to_string();
                let severity = severity_label(an["status"].as_str().unwrap_or("N/A"));
                let excerpt = an["report_excerpt"]
                    .as_str()
                    .unwrap_or("Sin hallazgos.")
                    .to_string();
                let excerpt_truncated = if excerpt.len() > 120 {
                    format!("{}...", &excerpt[..117])
                } else {
                    excerpt
                };

                let row_data = [module, severity, excerpt_truncated];
                y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, ROW_HEIGHT + 2.0);
                y_pos = draw_table_row(
                    &mut current_layer,
                    &font,
                    y_pos,
                    &row_data,
                    &an_col_widths,
                    i % 2 == 0,
                );
            }
        }
    }

    y_pos -= 10.0;
    y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 30.0);
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    current_layer.use_text(
        "4. Conclusiones",
        14.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font_bold,
    );
    y_pos -= 10.0;

    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    let conclusions = template_data["conclusions"]
        .as_str()
        .unwrap_or("Sin conclusiones.");

    for text_line in wrap_text(conclusions, 80) {
        y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 6.0);
        current_layer.use_text(&text_line, 10.0, Mm(MARGIN_LEFT), Mm(y_pos), &font);
        y_pos -= 6.0;
    }

    y_pos -= 15.0;
    y_pos = ensure_space(&doc, &mut current_layer, &font, y_pos, 20.0);
    let report_version = template_data["report_version"].as_str().unwrap_or("1.0");
    let report_status = template_data["report_status"].as_str().unwrap_or("DRAFT");
    current_layer.set_fill_color(Color::Rgb(Rgb::new(0.3, 0.3, 0.3, None)));
    current_layer.use_text(
        format!("Version {report_version} | Estado {report_status}"),
        9.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font,
    );
    y_pos -= 6.0;
    current_layer.use_text(
        "La integridad se verifica con el manifiesto separado.",
        7.0,
        Mm(MARGIN_LEFT),
        Mm(y_pos),
        &font,
    );

    draw_footer(&current_layer, &font);

    let file = File::create(output_path)
        .map_err(|e| ForensatorError::Report(format!("Failed to create PDF file: {}", e)))?;
    let mut writer = BufWriter::new(file);

    doc.save(&mut writer)
        .map_err(|e| ForensatorError::Report(format!("PDF save error: {}", e)))?;

    Ok(output_path.to_string())
}

fn ensure_space(
    doc: &PdfDocumentReference,
    current_layer: &mut PdfLayerReference,
    font: &IndirectFontRef,
    y_pos: f32,
    needed: f32,
) -> f32 {
    if y_pos - needed < MIN_Y {
        let (new_page, new_layer_idx) = doc.add_page(Mm(PAGE_WIDTH), Mm(PAGE_HEIGHT), "Layer 1");
        *current_layer = doc.get_page(new_page).get_layer(new_layer_idx);
        draw_footer(current_layer, font);
        PAGE_HEIGHT - 20.0
    } else {
        y_pos
    }
}

fn draw_footer(layer: &PdfLayerReference, font: &IndirectFontRef) {
    layer.set_fill_color(Color::Rgb(Rgb::new(0.5, 0.5, 0.5, None)));
    layer.use_text(
        "Generado por ForensatorAAP - Plataforma de Forense Digital",
        7.0,
        Mm(MARGIN_LEFT),
        Mm(10.0),
        font,
    );
}

fn draw_table_header(
    layer: &mut PdfLayerReference,
    font: &IndirectFontRef,
    y_pos: f32,
    headers: &[&str],
    col_widths: &[f32],
) -> f32 {
    layer.set_fill_color(Color::Rgb(Rgb::new(0.1, 0.14, 0.49, None)));
    let header_rect = Rect::new(
        Mm(MARGIN_LEFT),
        Mm(y_pos - HEADER_HEIGHT),
        Mm(USABLE_WIDTH),
        Mm(HEADER_HEIGHT),
    );
    layer.add_rect(header_rect);

    layer.set_fill_color(Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)));
    let mut x: f32 = MARGIN_LEFT + 2.0;
    for (i, header) in headers.iter().enumerate() {
        layer.use_text(*header, 8.0, Mm(x), Mm(y_pos - 2.0), font);
        x += col_widths[i];
    }

    layer.set_fill_color(Color::Rgb(Rgb::new(1.0, 1.0, 1.0, None)));
    layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));

    y_pos - HEADER_HEIGHT
}

fn draw_table_row(
    layer: &mut PdfLayerReference,
    font: &IndirectFontRef,
    y_pos: f32,
    data: &[String],
    col_widths: &[f32],
    alternate: bool,
) -> f32 {
    if alternate {
        layer.set_fill_color(Color::Rgb(Rgb::new(0.95, 0.95, 0.98, None)));
        let row_rect = Rect::new(
            Mm(MARGIN_LEFT),
            Mm(y_pos - ROW_HEIGHT),
            Mm(USABLE_WIDTH),
            Mm(ROW_HEIGHT),
        );
        layer.add_rect(row_rect);
    }

    layer.set_fill_color(Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)));
    let mut x: f32 = MARGIN_LEFT + 2.0;
    for (i, cell) in data.iter().enumerate() {
        let max_chars = ((col_widths[i] - 4.0) / 1.8) as usize;
        let display_text = if cell.len() > max_chars {
            format!("{}...", &cell[..max_chars.saturating_sub(3)])
        } else {
            cell.clone()
        };
        layer.use_text(&display_text, 7.0, Mm(x), Mm(y_pos - 1.5), font);
        x += col_widths[i];
    }

    y_pos - ROW_HEIGHT
}

fn format_size(size_bytes: Option<i64>) -> String {
    match size_bytes {
        Some(bytes) if bytes >= 1_073_741_824 => {
            format!("{:.2} GB", bytes as f64 / 1_073_741_824.0)
        }
        Some(bytes) if bytes >= 1_048_576 => format!("{:.2} MB", bytes as f64 / 1_048_576.0),
        Some(bytes) if bytes >= 1024 => format!("{:.2} KB", bytes as f64 / 1024.0),
        Some(bytes) => format!("{} B", bytes),
        None => "N/A".to_string(),
    }
}

fn severity_label(status: &str) -> String {
    match status {
        "completed" => "Info".to_string(),
        "failed" => "Error".to_string(),
        "pending" => "Pendiente".to_string(),
        "running" => "En progreso".to_string(),
        other => other.to_string(),
    }
}

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current_line = String::new();

    for word in text.split_whitespace() {
        if current_line.len() + word.len() + 1 > max_chars {
            lines.push(current_line.clone());
            current_line = word.to_string();
        } else {
            if !current_line.is_empty() {
                current_line.push(' ');
            }
            current_line.push_str(word);
        }
    }

    if !current_line.is_empty() {
        lines.push(current_line);
    }

    if lines.is_empty() {
        lines.push(String::new());
    }

    lines
}

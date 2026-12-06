use handlebars::Handlebars;
use serde_json::Value;
use std::path::Path;

use crate::error::{ForensatorError, Result};
use crate::reports::templates;

pub async fn generate_html_report(
    template_data: &Value,
    report_type: &str,
    output_path: &str,
) -> Result<String> {
    let mut hbs = Handlebars::new();
    hbs.set_strict_mode(false);

    templates::register_helpers(&mut hbs);

    let template = match report_type {
        "technical" => templates::technical_report_template(),
        "executive" => templates::executive_report_template(),
        _ => {
            return Err(ForensatorError::Report(format!(
                "Unknown report type: {}",
                report_type
            )))
        }
    };

    hbs.register_template_string("report", &template)
        .map_err(|e| ForensatorError::Report(format!("Template error: {}", e)))?;

    let rendered = hbs
        .render("report", template_data)
        .map_err(|e| ForensatorError::Report(format!("Render error: {}", e)))?;

    let path = Path::new(output_path);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    tokio::fs::write(output_path, &rendered).await?;

    Ok(output_path.to_string())
}

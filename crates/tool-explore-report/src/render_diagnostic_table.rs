//! Render the fork's human-readable diagnostic, never part of the MCP answer.
use crate::{render_diagnostic_files, render_diagnostic_header};
use serde_json::Value;
pub fn render_diagnostic_table(report: &Value) -> String {
    let mut lines = render_diagnostic_header(report);
    lines.extend(render_diagnostic_files(report["files"].as_array().map(Vec::as_slice).unwrap_or(&[])));
    lines.join(
        "
",
    )
}

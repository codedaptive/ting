//! `render_not_initialized`: `status` for a project with no index.

use super::log_message::log_message;
use ::cli_support_terminal::Glyphs;
use ::serde_json::json;
use ::shared::PROGRAM_NAME;
use std::io::{self, Write};
use std::path::Path;

/// The fork's not-initialized answer: with `json`, one line holding `initialized: false`, the running build's
/// `version`, the project and index paths and a null `lastIndexed`; otherwise the title, the project and the advice
/// to run `init`.
pub fn render_not_initialized(
    project: &Path, index_path: &Path, json: bool, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let c = &g.colors;
    if json {
        let value = json!({
            "initialized": false,
            "version": env!("CARGO_PKG_VERSION"),
            "projectPath": project.display().to_string(),
            "indexPath": index_path.display().to_string(),
            "lastIndexed": null,
        });
        return writeln!(out, "{value}");
    }
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    log_message(out, g, c.blue, g.info, &format!("Project: {}", project.display()))?;
    log_message(out, g, c.yellow, g.warn, "Not initialized")?;
    log_message(out, g, c.blue, g.info, &format!("Run \"{PROGRAM_NAME} init\" to initialize"))
}

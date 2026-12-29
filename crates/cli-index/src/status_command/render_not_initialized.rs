use super::log_message::log_message;
use super::not_initialized_json::not_initialized_json;
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn render_not_initialized(
    project: &Path, index_path: &Path, json: bool, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let c = &g.colors;
    if json {
        return writeln!(out, "{}", not_initialized_json(project, index_path));
    }
    writeln!(out, "\n{}\n", c.paint(c.bold, "Ting Status"))?;
    log_message(out, g, c.blue, g.info, &format!("Project: {}", project.display()))?;
    log_message(out, g, c.yellow, g.warn, "Not initialized")?;
    log_message(out, g, c.blue, g.info, &format!("Run \"{PROGRAM_NAME} init\" to initialize"))
}

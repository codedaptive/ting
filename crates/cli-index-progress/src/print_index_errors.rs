//! Ordered error-code counts and the result's conditional detail footers.

use super::format_number::format_number as number;
use super::log_line::log_line;
use super::log_style::LogStyle;
use ::cli_support_terminal::{clack_note, ClackLevel, Glyphs};
use ::shared_model::Severity;
use index_data::IndexResult;
use graph_data::DEFAULT_INDEX_DIR;
use std::io::{self, Write};

/// Prints the breakdown when files failed, or only the project detail hint when salvage warrants it. The breakdown
/// is a titled list in `Plain` and clack's "Error breakdown" note in `Clack`; the footers are info lines in `style`.
pub(super) fn print_index_errors(
    r: &IndexResult, project: bool, style: LogStyle, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let info =|message: &str, out: &mut dyn Write| log_line(style, ClackLevel::Info, message, g, out);
    if r.files_errored == 0 {
        if project && r.errors.iter().any(|e| e.code.as_deref() == Some("salvaged_stripped")) {
            info(&format!("See {DEFAULT_INDEX_DIR}/errors.log for details"), out)?;
        }
        return Ok(());
    }
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for e in r.errors.iter().filter(|e| e.severity == Severity::Error) {
        let code = e.code.as_deref().filter(|s| !s.is_empty()).unwrap_or("unknown");
        if let Some((_, n)) = counts.iter_mut().find(|(c, _)| *c == code) { *n += 1; }
        else { counts.push((code, 1)); }
    }
    let lines: Vec<String> = counts.into_iter().map(|(code, count)| format!("{} {}", number(count), error_label(code))).collect();
    match style {
        LogStyle::Plain => {
            writeln!(out, "Error breakdown")?;
            for line in &lines { writeln!(out, "{line}")?; }
        },
        LogStyle::Clack => clack_note("Error breakdown", &lines.join("\n"), g, out)?,
    }
    if project { info(&format!("See {DEFAULT_INDEX_DIR}/errors.log for details"), out)?; }
    if r.files_indexed > 0 {
        info(&format!("The index is fully usable {} only the failed files are missing.", g.dash), out)?;
    }
    Ok(())
}

fn error_label(code: &str) -> &str {
    match code {
        "parse_error" => "files failed to parse", "read_error" => "files could not be read",
        "size_exceeded" => "files exceeded size limit", "path_traversal" => "blocked paths",
        "unsupported_language" => "unsupported language", "parser_error" => "parser initialization failures",
        "kernel_cancelled" => "files cancelled mid-extraction", _ => code,
    }
}

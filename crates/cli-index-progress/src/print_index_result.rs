//! Indexing summaries: the fork's clack log lines, plain (glyph and message) or in clack's frame.

use super::format_number::format_number as number;
use super::log_line::log_line;
use super::print_index_errors::print_index_errors;
use super::print_index_warnings::print_index_warnings;
use super::log_style::LogStyle;
use ::cli_support_help::format_duration;
use ::cli_support_terminal::{ClackLevel, Glyphs};
use ::shared_model::Severity;
use index_data::IndexResult;
use std::io::{self, Write};

/// Prints the fork's result branches in `style`, each line at the level of the fork's `clack.log` call. The
/// builder that ran the build maintains `errors.log`; this only prints. Unsupported-extension detail is omitted
/// even when the result supplies it; no local rescan is performed.
pub fn print_index_result(
    r: &IndexResult, project: bool, style: LogStyle, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let line = |level: ClackLevel, message: &str, out: &mut dyn Write| log_line(style, level, message, g, out);
    let has_errors = r.files_errored > 0;
    if !r.success && !has_errors && r.files_indexed == 0 {
        let message = r.errors.iter().find(|e| e.severity == Severity::Error)
            .map(|e| e.message.clone())
            .unwrap_or_else(|| format!("Indexing failed {} no further details available", g.dash));
        return line(ClackLevel::Error, &message, out);
    }
    if r.files_indexed > 0 {
        let errors = if has_errors { format!(" ({} could not be parsed)", number(r.files_errored)) } else { String::new() };
        line(ClackLevel::Success, &format!("Indexed {} files{errors}", number(r.files_indexed)), out)?;
        line(ClackLevel::Info, &format!("{} nodes, {} edges in {}", number(r.nodes_created),
            number(r.edges_created), format_duration(r.timings.total_ms.max(0.0) as u64)), out)?;
        print_index_warnings(&r.errors, style, g, out)?;
    } else if has_errors {
        line(ClackLevel::Error, &format!("Indexing failed {} all {} files had errors", g.dash, number(r.files_errored)), out)?;
    } else if r.files_unsupported > 0 {
        line(ClackLevel::Warn, &format!("No supported source files found {} {} file(s) present, none in a language Ting indexes",
            g.dash, number(r.files_unsupported)), out)?;
        line(ClackLevel::Info, "Ting is inactive for this workspace — searches will return nothing. Use your own file tools here.", out)?;
    } else {
        line(ClackLevel::Warn, "No files found to index", out)?;
    }
    print_index_errors(r, project, style, g, out)
}

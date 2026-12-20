use ::tool_support::text::comma_count;
use super::{log_line, print_index_errors, print_index_warnings, LogStyle};
use ::cli_support::format_duration;
use ::cli_support::{ClackLevel, Glyphs};
use ::shared::Severity;
use ::index::IndexResult;
use std::io::{self, Write};

pub(crate) fn print_index_result(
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
        let errors = if has_errors { format!(" ({} could not be parsed)", comma_count(r.files_errored)) } else { String::new() };
        line(ClackLevel::Success, &format!("Indexed {} files{errors}", comma_count(r.files_indexed)), out)?;
        line(ClackLevel::Info, &format!("{} nodes, {} edges in {}", comma_count(r.nodes_created),
            comma_count(r.edges_created), format_duration(r.timings.total_ms.max(0.0) as u64)), out)?;
        print_index_warnings(&r.errors, style, g, out)?;
    } else if has_errors {
        line(ClackLevel::Error, &format!("Indexing failed {} all {} files had errors", g.dash, comma_count(r.files_errored)), out)?;
    } else if r.files_unsupported > 0 {
        line(ClackLevel::Warn, &format!("No supported source files found {} {} file(s) present, none in a language Ting indexes",
            g.dash, comma_count(r.files_unsupported)), out)?;
        line(ClackLevel::Info, "Ting is inactive for this workspace — searches will return nothing. Use your own file tools here.", out)?;
    } else {
        line(ClackLevel::Warn, "No files found to index", out)?;
    }
    print_index_errors(r, project, style, g, out)
}

//! Indexed-file warnings in the fork's fixed parse, partial, then salvage order.

use super::format_number::format_number as number;
use super::log_line::log_line;
use super::log_style::LogStyle;
use ::cli_support_terminal::{ClackLevel, Glyphs};
use ::shared_model::ExtractionError;
use ::shared_model::Severity;
use std::io::{self, Write};

/// Prints parse warnings, all partial messages, then a salvage count and first-three-entry path sample, each at
/// warn level in `style`. Entries retain input order within each group; only parse messages are severity-filtered,
/// as in the fork.
pub(super) fn print_index_warnings(
    errors: &[ExtractionError], style: LogStyle, g: &Glyphs, out: &mut dyn Write,
) -> io::Result<()> {
    let code_is = |e: &&ExtractionError, code: &str| e.code.as_deref() == Some(code);
    let mut warn = |message: &str| log_line(style, ClackLevel::Warn, message, g, out);
    for warning in errors.iter().filter(|e| code_is(e, "parse_error") && e.severity == Severity::Warning) {
        warn(&warning.message)?;
    }
    for warning in errors.iter().filter(|e| code_is(e, "index_partial")) {
        warn(&warning.message)?;
    }
    let salvaged: Vec<_> = errors.iter().filter(|e| code_is(e, "salvaged_stripped")).collect();
    if !salvaged.is_empty() {
        let sample = salvaged.iter().take(3).filter_map(|e| e.file_path.as_deref()).collect::<Vec<_>>().join(", ");
        let more = if salvaged.len() > 3 { ", ..." } else { "" };
        warn(&format!("{} file(s) indexed from comment-stripped source after repeated parse failures {} symbols may be incomplete ({sample}{more})",
            number(salvaged.len()), g.dash))?;
    }
    Ok(())
}

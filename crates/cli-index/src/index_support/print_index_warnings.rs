use ::tool_support::text::comma_count;
use super::{log_line, LogStyle};
use ::cli_support::{ClackLevel, Glyphs};
use ::shared::ExtractionError;
use ::shared::Severity;
use std::io::{self, Write};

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
            comma_count(salvaged.len()), g.dash))?;
    }
    Ok(())
}

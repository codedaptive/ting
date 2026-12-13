//! `write_partial_index_sign`: the partial-index sign after a command's answer from a partial folder.

use ::tool_support::folder::PARTIAL_INDEX_SIGN;
use std::io::Write;

/// Writes `PARTIAL_INDEX_SIGN` after `answer`, exactly what the command wrote to `out` as its answer. In the
/// command's JSON mode (`json`) the sign goes on `err` as one line, so stdout stays one parseable document (the MCP
/// form makes the sign its own content item for the same reason). Otherwise it goes on `out`, a blank line after the
/// answer's text (none when the answer is empty), ending in a newline. The caller decides that the folder is partial;
/// a failed write is returned.
pub fn write_partial_index_sign(
    answer: &str,
    json: bool,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> std::io::Result<()> {
    if json {
        return writeln!(err, "{PARTIAL_INDEX_SIGN}");
    }
    let separator = match answer {
        "" => "",
        text if text.ends_with('\n') => "\n",
        _ => "\n\n",
    };
    writeln!(out, "{separator}{PARTIAL_INDEX_SIGN}")
}

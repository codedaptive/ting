//! The end of a graph command's text answer: its completeness, stale and index lines (SPEC-ting-server rules 45
//! and 53).

use std::io::{self, Write};

/// Writes `answer` without its trailing newlines, one blank line, then `end`. The fork's answers end with one or two
/// newlines; either way exactly one blank line separates the answer from `end`.
pub fn write_answer_end(answer: &str, end: &str, out: &mut dyn Write) -> io::Result<()> {
    write!(out, "{}\n\n{end}", answer.trim_end_matches('\n'))
}

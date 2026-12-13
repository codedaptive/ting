//! `scannable`: whether the PHP property scans read a line at all.

/// Lines over 10,000 UTF-16 units are skipped, as the fork's `line.length > 10_000` skips generated statements.
const MAX_LINE: usize = 10_000;

/// Whether a line is read at all: the fork skips an empty line (`!line`) and one over `MAX_LINE` UTF-16 units.
pub fn scannable(line: &str) -> bool {
    !line.is_empty() && line.encode_utf16().take(MAX_LINE + 1).count() <= MAX_LINE
}

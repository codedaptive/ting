//! One 1-based line of a Python file's lines.

/// The text of 1-based line `ln`, empty before the first line or past the last (the fork's `lines[ln - 1] ?? ''`,
/// name-matcher.ts:843, :28136, :28145 and :28635).
pub fn python_line_at(lines: &[String], ln: usize) -> &str {
    ln.checked_sub(1).and_then(|i| lines.get(i)).map_or("", String::as_str)
}

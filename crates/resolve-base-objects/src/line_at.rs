//! `line_at`: a 1-based line's text.

/// The text of 1-based `line` in `lines`, empty for line 0 and past the file's end.
pub fn line_at(lines: &[String], line: u32) -> &str {
    let at = usize::try_from(line).ok().and_then(|l| l.checked_sub(1));
    at.and_then(|at| lines.get(at)).map_or("", String::as_str)
}

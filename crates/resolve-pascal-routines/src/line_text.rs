//! `line_text`: one line of a file's lines.

/// Line `line` (1-based) of `lines`, or `""` when there is none (the fork's `fileLines(...)[line - 1] ?? ''`,
/// pascal-scope.ts:150, 1242).
pub fn line_text(lines: &[String], line: u32) -> &str {
    line.checked_sub(1)
        .and_then(|i| usize::try_from(i).ok())
        .and_then(|i| lines.get(i))
        .map_or("", String::as_str)
}

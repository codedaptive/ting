//! `strip_line_comment`: the fork's `line.replace(/\/\/.*$/, '')`.

/// `line` up to its first `//` whose rest holds no `\r` or `\n` (JavaScript's `.` matches neither, and `$` without
/// the `m` flag is the end of the string); `line` whole when there is none. So a line still ending in `\r` keeps
/// its comment, as it does in the fork.
pub fn strip_line_comment(line: &[u8]) -> &[u8] {
    let mut at = 0;
    while at + 1 < line.len() {
        if line[at] == b'/' && line[at + 1] == b'/' && !line[at + 2..].iter().any(|&b| b == b'\r' || b == b'\n') {
            return &line[..at];
        }
        at += 1;
    }
    line
}

//! `line_suffix`: the `:<line>` after a path.

/// `:<line>`, or nothing for line 0: the fork writes `node.startLine ? `:${node.startLine}` : ''`, and 0 is falsy.
pub fn line_suffix(line: u32) -> String {
    if line == 0 {
        String::new()
    } else {
        format!(":{line}")
    }
}

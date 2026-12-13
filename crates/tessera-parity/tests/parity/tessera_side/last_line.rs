//! The last non-blank line of `text` (an adapter's stderr), or "" when there is none.
pub fn last_line(text: &str) -> &str {
    text.lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .unwrap_or("")
}

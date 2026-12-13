//! `head_text`: the first lines of a declaration, joined.

use shared_model::Node;

/// The declaration's text from its start column on its first line, then up to `more` further lines (never past its
/// end line), joined with spaces.
pub fn head_text(lines: &[String], node: &Node, more: usize) -> String {
    let first = (node.start_line as usize).saturating_sub(1);
    let line = lines.get(first).map(String::as_str).unwrap_or("");
    let mut parts = vec![line
        .get(node.start_column as usize..)
        .unwrap_or("")
        .to_string()];
    let last = (node.end_line as usize)
        .min(first + 1 + more)
        .min(lines.len());
    if last > first + 1 {
        parts.extend(lines[first + 1..last].iter().cloned());
    }
    parts.join(" ")
}

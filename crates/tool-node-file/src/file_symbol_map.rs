//! `file_symbol_map`: a file's symbols as a list.

use ::shared_model::Node;

/// How many symbols the map lists before `+N more`.
const LISTED: usize = 200;

/// The fork's `symbolMap`: `heading`, then per symbol `` - `<name>` (<kind>) <signature> — :<line> `` (the
/// signature's whitespace runs as single spaces, and nothing when there is none), at most 200.
pub fn file_symbol_map(heading: &str, nodes: &[Node]) -> Vec<String> {
    let mut lines = vec![heading.to_string()];
    for node in nodes.iter().take(LISTED) {
        let signature = node
            .signature
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| format!(" {}", s.split_whitespace().collect::<Vec<_>>().join(" ")))
            .unwrap_or_default();
        lines.push(format!(
            "- `{}` ({}){signature} — :{}",
            node.name, node.kind, node.start_line
        ));
    }
    if nodes.len() > LISTED {
        lines.push(format!("- … +{} more", nodes.len() - LISTED));
    }
    lines
}

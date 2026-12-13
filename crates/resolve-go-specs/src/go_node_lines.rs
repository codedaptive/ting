//! `go_node_lines`: the lines a Go declaration node spans.

use shared_model::Node;

/// The lines from `node`'s first through its last, at least its first, clamped to the file (the fork's
/// `lines.slice(n.startLine - 1, Math.max(n.startLine, n.endLine))`, `src/resolution/name-matcher.ts:27494, 27643`).
pub fn go_node_lines<'l>(lines: &'l [String], node: &Node) -> &'l [String] {
    let len = lines.len();
    let start = usize::try_from(node.start_line.saturating_sub(1)).unwrap_or(len).min(len);
    let end = usize::try_from(node.start_line.max(node.end_line)).unwrap_or(len).min(len);
    &lines[start..end.max(start)]
}

//! The separately capped outside-focus part of a callers answer.

use crate::node_list_line;
use shared_model::Node;
use std::collections::HashMap;

/// The fork's `outsideFocusLines` (src/mcp/tools.ts, 4fdda779): count the full outside set, show its first
/// `floor(limit)` nodes at declarations with relationship labels but no recursion markers, and retain the
/// numeric limit in the remainder marker, including fractional values.
pub(crate) fn outside_focus_lines(nodes: &[Node], labels: &HashMap<String, String>, limit: f64) -> String {
    let mut lines = vec![format!("## Outside focus ({})", nodes.len()), String::new()];
    for node in nodes.iter().take(limit.floor() as usize) {
        lines.push(node_list_line(node, labels.get(&node.id).map(String::as_str), None, false));
    }
    if nodes.len() as f64 > limit {
        lines.push(format!("- … +{} more (pass `limit` to widen)", nodes.len() as f64 - limit));
    }
    lines.join("\n")
}

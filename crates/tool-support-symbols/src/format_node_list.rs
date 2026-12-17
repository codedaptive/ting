//! `format_node_list`: a titled list of nodes.

use std::collections::{HashMap, HashSet};

use ::shared_model::Node;

use crate::node_list_line::node_list_line;

/// The fork's `formatNodeList` (src/mcp/tools.ts, 4fdda779): title and count, then one entry per node
/// with its relationship label, optional call-site location and self-call marker, keyed by node id.
pub fn format_node_list(
    nodes: &[Node],
    title: &str,
    labels: &HashMap<String, String>,
    locations: &HashMap<String, String>,
    recursive: &HashSet<String>,
) -> String {
    let mut lines = vec![format!("**{title} ({} found)**", nodes.len()), String::new()];
    for node in nodes {
        lines.push(node_list_line(
            node,
            labels.get(&node.id).map(String::as_str),
            locations.get(&node.id).map(String::as_str),
            recursive.contains(&node.id),
        ));
    }
    lines.join("\n")
}

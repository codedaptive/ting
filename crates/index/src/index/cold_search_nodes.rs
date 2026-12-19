use std::collections::HashMap;

use super::FileBundle;
use ::shared::Node;

pub(crate) fn cold_search_nodes(bundles: &[FileBundle]) -> Vec<Node> {
    let mut last: HashMap<&str, &Node> = HashMap::new();
    for node in bundles.iter().flat_map(|bundle| bundle.nodes.iter()) {
        last.insert(node.id.as_str(), node);
    }
    let mut nodes: Vec<Node> = last
        .into_values()
        .filter(|node| !node.id.is_empty() && !node.name.is_empty() && !node.file_path.is_empty())
        .cloned()
        .collect();
    nodes.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    nodes
}

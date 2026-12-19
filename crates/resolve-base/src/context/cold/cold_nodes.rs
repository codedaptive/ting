use ::shared::Node;
use std::collections::HashMap;

pub(super) fn cold_nodes(raw_nodes: &[Node]) -> Vec<Node> {
    let last: HashMap<_, _> = raw_nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut nodes = Vec::with_capacity(last.len());
    for n in last.into_values() {
        if n.id.is_empty() || n.name.is_empty() || n.file_path.is_empty() {
            continue;
        }
        let mut normalized = n.clone();
        normalized.is_exported = Some(n.is_exported.unwrap_or(false));
        normalized.is_async = Some(n.is_async.unwrap_or(false));
        normalized.is_static = Some(n.is_static.unwrap_or(false));
        normalized.is_abstract = Some(n.is_abstract.unwrap_or(false));
        nodes.push(normalized);
    }
    nodes.sort_unstable_by(|a, b| {
        a.file_path
            .cmp(&b.file_path)
            .then_with(|| a.start_line.cmp(&b.start_line))
            .then_with(|| a.id.cmp(&b.id))
    });
    nodes
}

use ::shared::Node;
use std::collections::HashMap;

pub(crate) fn rust_nodes_changed(before: &[Node], after: &[Node]) -> bool {
    if before.len() != after.len() {
        return true;
    }
    let mut counts = HashMap::new();
    for (nodes, delta) in [(before, 1), (after, -1)] {
        for node in nodes {
            *counts.entry((
                (node.kind, &node.name, &node.qualified_name, &node.file_path, node.language),
                (&node.docstring, &node.signature, node.visibility, &node.return_type),
                (node.is_exported, node.is_async, node.is_static, node.is_abstract),
                (&node.decorators, &node.type_parameters),
            )).or_insert(0) += delta;
        }
    }
    counts.values().any(|&count| count != 0)
}

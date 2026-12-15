//! The names after `is`: the last identifier under each `inheritance_specifier`'s `ancestor`, so a scoped path
//! names its final segment (fork solidity.ts:27-42).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn inheritance_ancestors(node: Node, source: &WalkSource<'_>) -> Vec<String> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| child.kind() == "inheritance_specifier")
        .filter_map(|child| child.child_by_field_name("ancestor"))
        .filter_map(last_identifier)
        .map(|identifier| source.node_text(identifier).to_string())
        .collect()
}

/// The last `identifier` in pre-order, the node itself included: the last of web-tree-sitter's
/// `descendantsOfType('identifier')`.
fn last_identifier(node: Node) -> Option<Node> {
    let mut cursor = node.walk();
    let children: Vec<Node> = node.children(&mut cursor).collect();
    children
        .into_iter()
        .rev()
        .find_map(last_identifier)
        .or_else(|| (node.kind() == "identifier").then_some(node))
}

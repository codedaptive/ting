//! A Scala type node's base type name for name matching (f2b04c92 tree-sitter.ts:235-265).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// `Monoid[Int]` is `Monoid`, the qualified `cats.Functor` is `Functor` (its last segment), and any other node is
/// named by its first `type_identifier` child. None for a node naming no type, such as an anonymous instance's body.
pub fn scala_base_type_name(node: Option<Node>, source: &WalkSource<'_>) -> Option<String> {
    let node = node?;
    let mut cursor = node.walk();
    let mut children = node.named_children(&mut cursor);
    let named = match node.kind() {
        "type_identifier" | "identifier" => Some(node),
        "generic_type" => return scala_base_type_name(node.named_child(0), source),
        "stable_type_identifier" | "stable_identifier" => children
            .filter(|c| matches!(c.kind(), "type_identifier" | "identifier"))
            .last(),
        _ => children.find(|c| c.kind() == "type_identifier"),
    };
    named.map(|n| source.node_text(n).to_string())
}

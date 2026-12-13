//! A supertype's name for an extends or implements reference (f2b04c92 tree-sitter.ts:216-233).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// A `generic_type` is named by its first named child that is not its `type_arguments` (`Store<T>` is `Store`); any
/// other node by its own text.
pub(crate) fn supertype_name(node: Node, source: &WalkSource<'_>) -> String {
    let named = (node.kind() == "generic_type")
        .then(|| {
            let mut cursor = node.walk();
            let found = node.named_children(&mut cursor).find(|c| c.kind() != "type_arguments");
            found
        })
        .flatten()
        .unwrap_or(node);
    source.node_text(named).to_string()
}

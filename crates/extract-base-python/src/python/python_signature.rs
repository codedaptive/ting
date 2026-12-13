//! getSignature, fork 4fdda779 languages/python.ts:53-62.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// The `parameters` text, followed by ` -> ` and the `return_type` text when the definition is annotated; None
/// without parameters.
pub(crate) fn python_signature(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut signature = source.node_text(node.child_by_field_name("parameters")?).to_string();
    if let Some(return_type) = node.child_by_field_name("return_type") {
        signature.push_str(" -> ");
        signature.push_str(source.node_text(return_type));
    }
    Some(signature)
}

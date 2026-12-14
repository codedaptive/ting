//! Dart method wrappers carry their native signature as an unnamed child.

use extract_base_context::Walker as _;
use crate::types::extract_type_refs_from_subtree_for;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub(crate) fn extract_dart_type_refs(ctx: &mut NativeWalker, node: Node, owner: &str) {
    let signature = if node.kind() == "method_signature" {
        node.named_children(&mut node.walk())
            .find(|n| {
                matches!(
                    n.kind(),
                    "function_signature"
                        | "getter_signature"
                        | "setter_signature"
                        | "constructor_signature"
                        | "factory_constructor_signature"
                )
            })
            .unwrap_or(node)
    } else {
        node
    };
    if signature.kind() != "redirecting_factory_constructor_signature" {
        extract_type_refs_from_subtree_for(ctx, signature, owner);
        return;
    }
    for child in signature.named_children(&mut signature.walk()) {
        if child.kind() != "type_identifier"
            || ctx
                .walk_source()
                .node_text(child)
                .trim_start_matches(['_', '$'])
                .starts_with(|c: char| c.is_ascii_uppercase())
        {
            extract_type_refs_from_subtree_for(ctx, child, owner);
        }
    }
}

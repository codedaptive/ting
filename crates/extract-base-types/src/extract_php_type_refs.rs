//! PHP type hints are native type nodes rather than type_identifier leaves.

use crate::walk_php_type_position;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

pub(crate) fn extract_php_type_refs(ctx: &mut ExtractorContext, node: Node, owner: &str) {
    let mut cursor = node.walk();
    if let Some(params) = node.named_children(&mut cursor).find(|n| n.kind() == "formal_parameters") {
        for param in params.named_children(&mut params.walk()) {
            for ty in param.named_children(&mut param.walk()).filter(|n| is_type(n.kind())) {
                walk_php_type_position(ctx, ty, owner);
            }
        }
    }
    for ty in node.named_children(&mut cursor).filter(|n| is_type(n.kind())) {
        walk_php_type_position(ctx, ty, owner);
    }
}

fn is_type(kind: &str) -> bool {
    matches!(
        kind,
        "named_type"
            | "optional_type"
            | "nullable_type"
            | "union_type"
            | "intersection_type"
            | "disjunctive_normal_form_type"
            | "primitive_type"
    )
}

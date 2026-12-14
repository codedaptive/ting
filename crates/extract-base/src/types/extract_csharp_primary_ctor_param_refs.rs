//! Primary constructor parameters live in a direct parameter_list, not a parameters field.

use crate::types::walk_csharp_type_position;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub fn extract_csharp_primary_ctor_param_refs(ctx: &mut NativeWalker, node: Node, owner: &str) {
    if ctx.extractor.language() != Language::Csharp {
        return;
    }
    let mut cursor = node.walk();
    let Some(params) = node.named_children(&mut cursor).find(|n| n.kind() == "parameter_list") else {
        return;
    };
    for param in params.named_children(&mut cursor).filter(|n| n.kind() == "parameter") {
        if let Some(ty) = param.child_by_field_name("type") {
            walk_csharp_type_position(ctx, ty, owner);
        }
    }
}

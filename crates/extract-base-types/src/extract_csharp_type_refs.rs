//! C# parameters, returns and wrapped field declarations expose distinct type fields.

use crate::walk_csharp_type_position;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

pub(crate) fn extract_csharp_type_refs(ctx: &mut ExtractorContext, node: Node, owner: &str) {
    if let Some(ty) = node
        .child_by_field_name("type")
        .or_else(|| node.child_by_field_name("returns"))
    {
        walk_csharp_type_position(ctx, ty, owner);
    }
    let mut cursor = node.walk();
    if let Some(wrapper) = node.named_children(&mut cursor).find(|n| n.kind() == "variable_declaration") {
        if let Some(ty) = wrapper.child_by_field_name("type") {
            walk_csharp_type_position(ctx, ty, owner);
        }
    }
    if let Some(params) = node.child_by_field_name("parameters") {
        for param in params.named_children(&mut cursor).filter(|n| n.kind() == "parameter") {
            if let Some(ty) = param.child_by_field_name("type") {
                walk_csharp_type_position(ctx, ty, owner);
            }
        }
    }
}

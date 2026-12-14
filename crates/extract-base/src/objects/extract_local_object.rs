//! Local object owners are not cross-scope value targets, and data expressions keep the enclosing owner.

use extract_base_context::Walker as _;
use crate::objects::extract_object_members;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::docstring_for;
use crate::syntax::initializer_signature;

pub fn extract_local_object(ctx: &mut NativeWalker, node: Node) -> bool {
    let Some(name) = node.child_by_field_name("name").filter(|n| n.kind() == "identifier") else {
        return false;
    };
    let Some(object) = node.child_by_field_name("value").and_then(|v| ctx.owned_object_value(v)) else {
        return false;
    };
    let kind = if node
        .parent()
        .is_some_and(|p| ctx.extractor.metadata().is_const_in(p, &ctx.walk_source()))
    {
        NodeKind::Constant
    } else {
        NodeKind::Variable
    };
    let Some(index) = ctx.create_node_with_target(
        kind,
        &ctx.walk_source().node_text(name).to_string(),
        node,
        NodeExtra {
            docstring: docstring_for(node, ctx),
            signature: Some(initializer_signature(ctx.walk_source().node_text(object))),
            is_exported: Some(false),
            ..Default::default()
        },
        false,
    ) else {
        return false;
    };
    let owner = ctx.result.nodes[index].id.clone();
    ctx.extract_variable_type_annotation_for(node, &owner);
    extract_object_members(ctx, object, &owner, false, false);
    true
}

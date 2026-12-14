//! Only immediate object/intersection operands contribute synthetic alias members.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker, NodeExtra};
use crate::symbols::docstring_for;
use crate::types::extract_type_annotations_for;

pub(crate) fn extract_ts_type_alias_members(ctx: &mut NativeWalker, value: Node, alias: ExtractedNodeIndex) {
    let objects: Vec<_> = match value.kind() {
        "object_type" => vec![value],
        "intersection_type" => value
            .named_children(&mut value.walk())
            .filter(|n| n.kind() == "object_type")
            .collect(),
        _ => return,
    };
    let owner = ctx.result.nodes[alias].id.clone();
    let name = ctx.result.nodes[alias].name.clone();
    let stack = ctx.node_stack.clone();
    ctx.push_scope(owner.clone());
    for object in objects {
        for member in object
            .named_children(&mut object.walk())
            .filter(|n| matches!(n.kind(), "property_signature" | "method_signature"))
        {
            let Some(key) = member.child_by_field_name("name") else {
                continue;
            };
            let key = ctx.walk_source().node_text(key);
            if key.is_empty() {
                continue;
            }
            let function_type = member
                .child_by_field_name("type")
                .is_some_and(|ty| ty.named_children(&mut ty.walk()).any(|n| n.kind() == "function_type"));
            let kind = if member.kind() == "method_signature" || function_type {
                NodeKind::Method
            } else {
                NodeKind::Property
            };
            ctx.create_node(
                kind,
                key,
                member,
                NodeExtra {
                    docstring: docstring_for(member, ctx),
                    signature: Some(ctx.walk_source().node_text(member).to_string()),
                    qualified_name: Some(format!("{name}::{key}")),
                    ..Default::default()
                },
            );
            extract_type_annotations_for(ctx, member, &owner);
        }
    }
    ctx.node_stack = stack;
}

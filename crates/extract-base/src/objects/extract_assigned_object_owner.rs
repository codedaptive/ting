//! Global-host assignments get file containment; other dotted objects keep their enclosing container.

use extract_base_context::Walker as _;
use crate::objects::{extract_object_members, object_owner_path};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::docstring_for;
use crate::syntax::initializer_signature;

pub fn extract_assigned_object_owner(ctx: &mut NativeWalker, node: Node, module_level: bool) -> bool {
    let Some(object) = node.child_by_field_name("right").and_then(|n| ctx.owned_object_value(n)) else {
        return false;
    };
    let Some(path) = node
        .child_by_field_name("left")
        .and_then(|n| object_owner_path(n, &ctx.walk_source()))
    else {
        return false;
    };
    if path.len() == 1 && !module_level {
        return false;
    }
    let Some(name) = path.last() else {
        return false;
    };
    let qualified = (path.len() > 1).then(|| path.join("."));
    let global = path.len() > 1 && path.first().is_some_and(|n| matches!(n.as_str(), "window" | "globalThis"));
    let stack = ctx.node_stack.clone();
    if global {
        ctx.node_stack.truncate(1);
    }
    let statement = node.parent().filter(|n| n.kind() == "expression_statement").unwrap_or(node);
    let created = ctx.create_node_with_target(
        NodeKind::Variable,
        name,
        node,
        NodeExtra {
            docstring: docstring_for(statement, ctx),
            signature: Some(initializer_signature(ctx.walk_source().node_text(object))),
            is_exported: Some(false),
            qualified_name: qualified.clone(),
            ..Default::default()
        },
        path.len() == 1 || global,
    );
    ctx.node_stack = stack;
    let Some(index) = created else {
        return false;
    };
    let owner = ctx.result.nodes[index].id.clone();
    if let Some(qualified) = qualified {
        ctx.object_path_owners.insert(owner.clone(), qualified);
    }
    extract_object_members(ctx, object, &owner, false, global);
    true
}

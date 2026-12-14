//! Owned functions run under the literal's owner; other members use the caller-selected value scope.

use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{owned_member, NativeWalker};
use crate::symbols::extract_callable;

pub(crate) fn extract_object_members(
    ctx: &mut NativeWalker,
    object: Node,
    owner: &str,
    values_under_owner: bool,
    global: bool,
) {
    let enclosing = ctx.node_stack.clone();
    let mut owner_stack = if global {
        enclosing.iter().take(1).cloned().collect()
    } else {
        enclosing.clone()
    };
    owner_stack.push(owner.to_string());
    let value_stack = if values_under_owner {
        owner_stack.clone()
    } else {
        enclosing.clone()
    };
    ctx.node_stack = value_stack.clone();
    ctx.capture_fn_refs(object);
    for member in object.named_children(&mut object.walk()) {
        if let Some((function, key)) = owned_member(member) {
            ctx.node_stack = owner_stack.clone();
            extract_callable(ctx, function, NodeKind::Function, Some(key));
        } else {
            ctx.node_stack = value_stack.clone();
            ctx.visit_function_body(member, "");
        }
    }
    ctx.node_stack = enclosing;
}

use extract_base_context::Walker as _;

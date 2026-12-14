//! C++ local function-pointer bindings for the enclosing symbol (f2b04c92 tree-sitter.ts:7278-7311, 7567-7594).

use extract_base_context::Walker as _;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::cppmacro::strip_cpp_template_args;

/// Records `auto kernel = &fn<…>;` declarations and `kernel = &other_fn<…>;` reassignments in a C++ body, so a
/// call through the local links to every real target. The body walk meets these in source order and C++ declares
/// before use, so the bindings are in place before the call that reads them.
pub(crate) fn record_cpp_fn_ptr_bindings(ctx: &mut NativeWalker, node: Node) {
    match node.kind() {
        "declaration" => {
            let mut cursor = node.walk();
            let bindings: Vec<_> = node
                .named_children(&mut cursor)
                .filter(|c| c.kind() == "init_declarator")
                .filter_map(|c| {
                    let local = c.child_by_field_name("declarator").filter(|d| d.kind() == "identifier")?;
                    Some((local, c.child_by_field_name("value")))
                })
                .collect();
            for (local, value) in bindings {
                record_cpp_fn_ptr_binding(ctx, local, value);
            }
        }
        "assignment_expression" => {
            if let Some(local) = node.child_by_field_name("left").filter(|l| l.kind() == "identifier") {
                record_cpp_fn_ptr_binding(ctx, local, node.child_by_field_name("right"));
            }
        }
        _ => {}
    }
}

/// Only the address-of shape binds (`local = &fn`, `&fn<…>`, `&ns::fn<…>`): a bare identifier is any value copy,
/// and linking through it would guess.
fn record_cpp_fn_ptr_binding(ctx: &mut NativeWalker, local: Node, value: Option<Node>) {
    let Some(value) = value.filter(|v| v.kind() == "pointer_expression") else {
        return;
    };
    if value.child(0).map(|c| c.kind()) != Some("&") {
        return;
    }
    let target = value
        .child_by_field_name("argument")
        .or_else(|| value.named_child(0))
        .filter(|a| matches!(a.kind(), "identifier" | "template_function" | "qualified_identifier"));
    let (Some(target), Some(caller)) = (target, ctx.node_stack.last().filter(|id| !id.is_empty())) else {
        return;
    };
    let local = ctx.walk_source().node_text(local);
    let target = strip_cpp_template_args(ctx.walk_source().node_text(target));
    if target.is_empty() || target == local {
        return;
    }
    let targets = ctx
        .dependencies
        .cpp_fn_ptrs
        .entry(caller.clone())
        .or_default()
        .entry(local.to_string())
        .or_default();
    if !targets.contains(&target) {
        targets.push(target);
    }
}

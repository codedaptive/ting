//! nix.ts:268-320: function application, where Nix's imports and calls are.

use super::{direct_callee_name, emit_apply_call, emit_file_import, static_import_path};
use ::extract_base::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

/// A curried chain (`f a b`) reports once, at its outermost apply: an apply that is its parent apply's function is
/// skipped unless it is a direct `import` / `builtins.import`, which reports its static argument path as an import.
/// Any other reporting apply emits its call (`emit_apply_call`). Every named child is walked either way.
pub(crate) fn handle_apply_expression(node: Node, ctx: &mut ExtractorContext) {
    let is_direct_import =
        matches!(direct_callee_name(node, &ctx.walk_source()).as_deref(), Some("import" | "builtins.import"));
    let is_callee_of_parent = node
        .parent()
        .filter(|parent| parent.kind() == "apply_expression")
        .and_then(|parent| parent.child_by_field_name("function").or_else(|| parent.named_child(0)))
        .is_some_and(|function| function == node);
    if is_direct_import {
        let argument = node.child_by_field_name("argument").or_else(|| node.named_child(1));
        if let Some(path) = argument.and_then(|arg| static_import_path(arg, &ctx.walk_source())) {
            emit_file_import(ctx, &path, node);
        }
    } else if !is_callee_of_parent {
        emit_apply_call(node, ctx);
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        ctx.visit_from_hook(child);
    }
}

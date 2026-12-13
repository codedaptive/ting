//! Walking a node of an error-recovered C++ file in the scopes its source braces put it in
//! (f2b04c92 tree-sitter.ts:1517-1535).

use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

/// Error recovery can close a scope at the wrong `}` or run one past its own, so the rest of a class parses
/// as declarations of the namespace around it. The braces' namespaces apply everywhere; the braces' classes
/// replace the stack only at declaration level, where nothing but class scopes sits above the file node, so
/// inside a function the walk's own stack stands. `dispatch` is the walk of `node` itself.
pub(crate) fn visit_in_cpp_brace_scope(ctx: &mut ExtractorContext, node: Node, dispatch: impl FnOnce(&mut ExtractorContext)) {
    let Some(state) = ctx.cpp_brace.as_ref() else {
        dispatch(ctx);
        return;
    };
    let at = state.utf16_at.get(ctx.layer.start_byte(node)).copied().unwrap_or_default();
    let namespaces = std::mem::replace(&mut ctx.namespace_prefix, state.scopes.namespaces_at(at));
    let mut base = ctx.node_stack.len();
    while base > 1 && state.class_scope_ids.contains(&ctx.node_stack[base - 1]) {
        base -= 1;
    }
    let mut walked = None;
    if base == 1 {
        let classes = state.class_scopes.at(at);
        if classes[..] != ctx.node_stack[base..] {
            walked = Some(ctx.node_stack.split_off(base));
            ctx.node_stack.extend(classes);
        }
    }
    dispatch(ctx);
    if let Some(walked) = walked {
        ctx.node_stack.truncate(base);
        ctx.node_stack.extend(walked);
    }
    ctx.namespace_prefix = namespaces;
}

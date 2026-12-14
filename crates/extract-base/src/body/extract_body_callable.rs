//! Named functions inside a body become their own nodes (f2b04c92 tree-sitter.ts:7637-7706).

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::calls::{curried_wrapper_bound_name, declarator_bound_function, react_hook_bound_name};
use crate::context::NativeWalker;
use crate::symbols::{extract_callable, extract_name};

/// A function declaration or named function expression, or an anonymous one a binding names: a React handler hook
/// (`const onPress = useCallback(() => {…})`), a curried wrapper (`const run = Effect.fn("x")(function* () {…})`),
/// or a simple declarator (`const handleClear = () => {…}`, #1669). The function walks its own body, so true means
/// the subtree is consumed. Any other anonymous function keeps its calls with the enclosing owner.
pub(crate) fn extract_body_callable(ctx: &mut NativeWalker, node: Node) -> bool {
    if !ctx.extractor.function_types().contains(&node.kind()) {
        return false;
    }
    let name = extract_name(node, ctx);
    if !name.is_empty() && name != "<anonymous>" {
        extract_callable(ctx, node, NodeKind::Function, None);
        return true;
    }
    let language = ctx.extractor.language();
    let bound = react_hook_bound_name(node, &ctx.walk_source(), language)
        .or_else(|| curried_wrapper_bound_name(node, &ctx.walk_source(), language));
    if let Some(binding) = bound {
        extract_callable(ctx, node, NodeKind::Function, Some(binding));
        return true;
    }
    if declarator_bound_function(node, &ctx.walk_source(), language) {
        extract_callable(ctx, node, NodeKind::Function, None);
        return true;
    }
    false
}

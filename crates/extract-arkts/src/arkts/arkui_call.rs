//! The ArkTS branch of the fork's extractCall, fork 4fdda779 tree-sitter.ts:5742-5910: the three build()-DSL shapes
//! that carry UI-attribute chains. Each attribute is a call ref named with a leading dot (`.width`). The fork routes
//! dot-prefixed names to a matcher that resolves only to @Extend/@Styles/@AnimatableExtend/@Builder helpers, so
//! framework attributes never bind to same-named symbols (tree-sitter.ts:5742-5751). Ting's resolver has no such
//! strategy yet, so these refs stay unresolved.

use super::chained_call::chained_call;
use super::component_call::component_call;
use super::detached_attribute::detached_attribute;
use ::extract_base::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

/// True when the call was handled here (the fork returns), false when it falls through to the generic call paths.
/// Without a calling scope nothing is handled: the generic path then returns too (tree-sitter.ts:5402-5406).
pub(crate) fn arkui_call(node: Node, ctx: &mut ExtractorContext) -> bool {
    if !matches!(ctx.node_stack.last(), Some(caller) if !caller.is_empty()) {
        return false;
    }
    match node.kind() {
        "arkui_component_expression" => component_call(node, ctx),
        "call_expression" => return chained_call(node, ctx),
        "leading_dot_expression" => detached_attribute(node, ctx),
        _ => return false,
    }
    true
}

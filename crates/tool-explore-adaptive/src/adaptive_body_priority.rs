//! Exact definitions precede named and unnamed spine bodies, then unique names and named base methods.
use crate::{is_adaptive_callable, AdaptiveRoles};
use shared_model::Node;
use tool_explore_budget::RenderContext;
pub(crate) fn adaptive_body_priority(ctx: &RenderContext<'_>, roles: &AdaptiveRoles<'_>, node: &Node) -> u8 {
    if !is_adaptive_callable(node.kind) {
        return 99;
    }
    if ctx.gather.exact_ids.contains(&node.id) {
        return 0;
    }
    if roles.spine.contains(node.id.as_str()) {
        return if roles.named.contains(node.id.as_str()) { 1 } else { 2 };
    }
    if ctx.flow.unique_ids.contains(&node.id) {
        return 3;
    }
    if roles.defines && roles.named.contains(node.id.as_str()) {
        return 4;
    }
    99
}

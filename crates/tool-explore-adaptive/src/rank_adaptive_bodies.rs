//! Stable adaptive body order is independent of source-order skeleton emission.
use crate::{adaptive_body_priority, AdaptiveBody, AdaptiveRoles};
use shared_model::Node;
use tool_explore_budget::RenderContext;
pub(crate) fn rank_adaptive_bodies<'a>(
    ctx: &RenderContext<'_>,
    roles: &AdaptiveRoles<'_>,
    symbols: &[&'a Node],
) -> Vec<AdaptiveBody<'a>> {
    let mut ranked = Vec::new();
    for &node in symbols {
        if node.end_line < node.start_line {
            continue;
        }
        let priority = adaptive_body_priority(ctx, roles, node);
        if priority < 99 {
            ranked.push(AdaptiveBody {
                node,
                priority,
                spine_order: ctx.flow.chain.iter().position(|s| s.node.id == node.id).unwrap_or(usize::MAX),
            });
        }
    }
    ranked.sort_by_key(|body| (body.priority, body.spine_order, body.node.start_line));
    ranked
}

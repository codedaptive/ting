//! Read the family evidence before admission; only indexed hierarchy edges establish polymorphic redundancy.
use crate::AdaptiveRoles;
use graph::graph::reader::GraphReader;
use shared::{EdgeKind, NodeKind};
use tool_explore_budget::RenderContext;
use tool_explore_rank::ExploreFileGroup;
pub(crate) fn collect_adaptive_roles<'a>(
    ctx: &'a RenderContext<'_>,
    group: &ExploreFileGroup,
) -> AdaptiveRoles<'a> {
    let graph = ctx.project.graph();
    let hierarchy = [EdgeKind::Extends, EdgeKind::Implements];
    let defines = group
        .nodes
        .iter()
        .filter(|n| {
            matches!(
                n.kind,
                NodeKind::Class
                    | NodeKind::Interface
                    | NodeKind::Struct
                    | NodeKind::Union
                    | NodeKind::Trait
                    | NodeKind::Protocol
                    | NodeKind::TypeAlias
            )
        })
        .any(|n| graph.incoming_edges(&n.id, &hierarchy).len() >= 3);
    let sibling = group.nodes.iter().any(|n| {
        graph
            .outgoing_edges(&n.id, &hierarchy)
            .iter()
            .any(|e| graph.incoming_edges(&e.target, &hierarchy).len() >= 3)
    });
    AdaptiveRoles {
        spine: ctx.flow.chain.iter().map(|s| s.node.id.as_str()).collect(),
        named: ctx.flow.named.iter().chain(&ctx.flow.dynamic_named).map(|n| n.id.as_str()).collect(),
        defines,
        sibling,
    }
}

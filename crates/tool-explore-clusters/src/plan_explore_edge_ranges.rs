use crate::ExploreRange;
use ::shared::{Edge, Node};
use graph::graph::reader::GraphReader;
use graph::graph::traversal::Subgraph;
use std::collections::HashSet;
use tool_explore_budget::RenderContext;
use tool_explore_gather::is_c_member_type_edge;
use tool_explore_rank::ExploreFileGroup;
use tool_explore_source::SourceView;

pub(crate) fn plan_explore_edge_ranges(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    view: &SourceView<'_>,
) -> Vec<ExploreRange> {
    plan_edge_ranges_over(&group.nodes, &ctx.gather.subgraph, view.line_count(), |id| {
        ctx.project.graph().outgoing_edges(id, &[])
    })
}

/// The edge loop of `plan_explore_edge_ranges`, with the graph read passed in as `outgoing` so it
/// runs without a store.
pub(super) fn plan_edge_ranges_over(
    nodes: &[Node],
    subgraph: &Subgraph,
    line_count: u32,
    outgoing: impl Fn(&str) -> Vec<Edge>,
) -> Vec<ExploreRange> {
    let mut ranges = Vec::new();
    let mut edge_lines = HashSet::new();
    for n in nodes {
        for e in outgoing(&n.id) {
            let Some(line) = e.line.filter(|&line| line > 0 && line <= line_count) else {
                continue;
            };
            if e.kind == ::shared::EdgeKind::Contains
                || is_c_member_type_edge(n, e.kind)
                || !edge_lines.insert((line, e.target.clone()))
            {
                continue;
            }
            ranges.push(ExploreRange {
                start: line,
                end: line,
                name: subgraph.get(&e.target).map_or_else(|| e.kind.to_string(), |n| n.name.clone()),
                kind: e.kind.to_string(),
                importance: 2.0,
                spine: false,
                spine_call_line: None,
                qualified_name: None,
                named: false,
                definition: false,
            });
        }
    }
    ranges
}

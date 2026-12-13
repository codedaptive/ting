//! Granular definitions, edge sites and exact line anchors; whole-file envelopes cannot swallow them.
use crate::{ExploreRange, EXACT_IMPORTANCE};
use graph::graph::reader::GraphReader;
use shared::NodeKind;
use std::collections::HashSet;
use tool_explore_budget::RenderContext;
use tool_explore_gather::entry_connection_ids;
use tool_explore_rank::ExploreFileGroup;
use tool_explore_source::SourceView;
pub(crate) fn plan_file_ranges(
    ctx: &RenderContext<'_>,
    group: &ExploreFileGroup,
    view: &SourceView<'_>,
) -> Vec<ExploreRange> {
    let mut nodes = group.nodes.clone();
    for n in ctx.flow.named.iter().chain(&ctx.flow.dynamic_named) {
        if n.file_path == group.path && !nodes.iter().any(|e| e.id == n.id) {
            nodes.push(n.clone());
        }
    }
    for id in &ctx.gather.exact_ids {
        if nodes.iter().any(|n| &n.id == id) {
            continue;
        }
        if let Some(n) = ctx.project.graph().node_by_id(id) {
            if n.file_path == group.path {
                nodes.push(n);
            }
        }
    }
    let entries = ctx.gather.subgraph.roots.iter().chain(&ctx.gather.named_ids).cloned().collect::<HashSet<_>>();
    let connected = entry_connection_ids(ctx.gather);
    let mut ranges = Vec::new();
    for n in nodes {
        if n.start_line == 0 || n.end_line < n.start_line || n.start_line > view.line_count() {
            continue;
        }
        let envelope = matches!(
            n.kind,
            NodeKind::File
                | NodeKind::Module
                | NodeKind::Class
                | NodeKind::Struct
                | NodeKind::Union
                | NodeKind::Interface
                | NodeKind::Enum
                | NodeKind::Namespace
                | NodeKind::Protocol
                | NodeKind::Trait
                | NodeKind::Component
        );
        if envelope && f64::from(n.end_line - n.start_line + 1) > f64::from(view.line_count()) * 0.5 {
            continue;
        }
        let importance = if ctx.gather.exact_ids.contains(&n.id) {
            EXACT_IMPORTANCE
        } else if entries.contains(&n.id) {
            10.0
        } else if ctx.flow.named.iter().chain(&ctx.flow.dynamic_named).any(|m| m.id == n.id) {
            9.0
        } else if ctx.gather.glue_ids.contains(&n.id) {
            6.0
        } else if connected.contains(&n.id) {
            3.0
        } else {
            1.0
        };
        ranges.push(ExploreRange {
            start: n.start_line,
            end: n.end_line.min(view.line_count()),
            name: n.name,
            kind: n.kind.to_string(),
            importance,
            spine: ctx.flow.chain.iter().any(|s| s.node.id == n.id),
            spine_call_line: ctx.flow.call_sites.get(&n.id).copied(),
            qualified_name: Some(n.qualified_name),
            named: ctx.gather.named_ids.contains(&n.id)
                || ctx.flow.named.iter().chain(&ctx.flow.dynamic_named).any(|m| m.id == n.id),
            definition: true,
        });
    }
    ranges.extend(crate::plan_explore_edge_ranges(ctx, group, view));
    for span in ctx.gather.anchor_spans.get(&group.path).into_iter().flatten() {
        if span.start > view.line_count() {
            continue;
        }
        let end = span.end.min(view.line_count());
        ranges.push(ExploreRange {
            start: span.start,
            end,
            name: format!("lines {}-{end}", span.start),
            kind: "range".into(),
            importance: EXACT_IMPORTANCE,
            spine: false,
            spine_call_line: None,
            qualified_name: None,
            named: true,
            definition: false,
        });
    }
    ranges.sort_by_key(|r| r.start);
    ranges
}

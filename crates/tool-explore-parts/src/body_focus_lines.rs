//! Anchors, next-hop sites and calls into the question's other symbols fund body windows.
use graph::graph::reader::GraphReader;
use shared::Node;
use std::collections::HashSet;
use tool_explore_budget::RenderContext;
pub fn body_focus_lines(ctx: &RenderContext<'_>, node: &Node) -> Vec<u32> {
    let mut focus = ctx
        .gather
        .anchors
        .iter()
        .filter(|a| a.file == node.file_path && a.start > node.start_line && a.start <= node.end_line)
        .map(|a| a.start)
        .collect::<Vec<_>>();
    if let Some(&line) = ctx.flow.call_sites.get(&node.id) {
        focus.push(line);
    }
    let ids = ctx
        .gather
        .exact_ids
        .iter()
        .cloned()
        .chain(ctx.flow.named.iter().chain(&ctx.flow.dynamic_named).map(|n| n.id.clone()))
        .chain(ctx.flow.chain.iter().map(|s| s.node.id.clone()))
        .collect::<HashSet<_>>();
    let mut calls = ctx
        .project
        .graph()
        .outgoing_edges(&node.id, &[])
        .into_iter()
        .filter(|e| e.target != node.id && ids.contains(&e.target))
        .filter_map(|e| e.line)
        .filter(|&line| line > node.start_line && line <= node.end_line)
        .collect::<Vec<_>>();
    calls.sort();
    focus.extend(calls);
    let mut out = Vec::new();
    for line in focus {
        if !out.contains(&line) {
            out.push(line);
        }
        if out.len() >= 6 {
            break;
        }
    }
    out
}

//! Narrative is optional; precise named identity survives even when no three-node flow connects. Each hop line
//! ends with its edge's uncertainty marks (SPEC rule 49).
use crate::{build_polymorphic_boundaries, collect_synth_links, polymorphic_section, synth_edge_note};
use std::collections::HashSet;
use tool_explore_boundaries::build_dynamic_boundaries;
use tool_explore_flow::{flow_edge_marks, ExploreFlow};
use tool_support_project::IndexedProject;
pub fn build_flow_narrative(
    project: &IndexedProject,
    flow: &mut ExploreFlow,
    prefixes: Option<&[String]>,
    node_listed: bool,
) -> Result<String, String> {
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    if flow.tokens.len() < 2 {
        return Ok(String::new());
    }
    let main = flow.chain.len() >= 3;
    let path = flow.chain.iter().map(|s| s.node.id.clone()).collect::<HashSet<_>>();
    let mut uncovered = Vec::new();
    if !main {
        uncovered.extend(flow.named.iter().filter(|n| !path.contains(&n.id)).cloned());
    } else {
        for (_, ids) in &flow.token_nodes {
            if ids.is_empty() || ids.iter().any(|id| path.contains(id)) {
                continue;
            }
            for id in ids {
                if let Some(n) = flow.named.iter().find(|n| &n.id == id) {
                    uncovered.push(n.clone());
                }
            }
        }
    }
    uncovered.sort_by_key(|n| std::cmp::Reverse(flow.unique_ids.contains(&n.id)));
    let mut scans = Vec::new();
    if main && !uncovered.is_empty() {
        if let Some(last) = flow.chain.last() {
            scans.push(last.node.clone());
        }
    }
    scans.extend(uncovered);
    let boundaries = if !scans.is_empty() {
        build_dynamic_boundaries(project, &scans, &flow.named, prefixes, node_listed)?
    } else {
        String::new()
    };
    let poly = polymorphic_section(flow, prefixes, |f| build_polymorphic_boundaries(project, f));
    let links = collect_synth_links(project, flow, main, prefixes);
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    if !main && boundaries.is_empty() && poly.is_empty() && links.is_empty() {
        flow.chain.clear();
        flow.call_sites.clear();
        flow.named.retain(|n| flow.precise_ids.contains(&n.id));
        flow.dynamic_named.retain(|n| flow.precise_ids.contains(&n.id));
        flow.unique_ids.retain(|id| flow.precise_ids.contains(id));
        return Ok(String::new());
    }
    let mut lines = Vec::new();
    if main {
        lines.extend(["**Flow (call path among the symbols you queried)**".into(), String::new()]);
        for (i, step) in flow.chain.iter().enumerate() {
            if let (Some(edge), true) = (&step.edge, i > 0) {
                // A step's edge runs from the previous step's node to this one, so only a step after the first
                // prints a hop line.
                let from = &flow.chain[i - 1].node;
                let condition = tool_explore_flow::flow_branch_label(project, from, edge)?;
                let when = if condition.is_empty() { String::new() } else { format!(" (when {condition})") };
                lines.push(format!(
                    "   ↓ {}{when}{}",
                    synth_edge_note(Some(edge), prefixes).unwrap_or_else(|| edge.kind.to_string()),
                    flow_edge_marks(edge, from, &step.node)
                ));
            }
            lines.push(format!(
                "{}. {} ({}:{})",
                i + 1,
                step.node.name,
                step.node.file_path,
                step.node.start_line
            ));
        }
        lines.push(String::new());
    }
    if !links.is_empty() {
        lines.extend([
            "**Dynamic-dispatch links among your symbols**".into(),
            "(synthesized — the indirect hops grep/Read would reconstruct; the `@file:line` is the wiring site)"
                .into(),
            String::new(),
        ]);
        lines.extend(links);
        lines.push(String::new());
    }
    if !boundaries.is_empty() {
        lines.push(boundaries);
    }
    if !poly.is_empty() {
        lines.push(poly);
    }
    lines.push(
        if flow.named.len() < 2 {
            "> Full source for these symbols is below.\n"
        } else {
            "> Full source for these symbols is below — the call flow among them, followed by their bodies."
        }
        .into(),
    );
    lines.push(String::new());
    Ok(lines.join("\n"))
}

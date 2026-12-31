use super::{
    build_dynamic_boundaries, build_polymorphic_boundaries, collect_synth_links, flow_edge_marks,
    polymorphic_section, synth_edge_note, ExploreFlow,
};
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;
use std::collections::HashSet;
pub(crate) fn build_flow_narrative(
    project: &IndexedProject,
    top: &SparseTop,
    flow: &mut ExploreFlow,
    prefixes: Option<&[String]>,
    node_listed: bool,
    held: &dyn Fn(&str) -> bool,
) -> Result<String, String> {
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    if flow.tokens.len() < 2 {
        return Ok(String::new());
    }
    let main = flow.chain.len() >= 3;
    let scans = boundary_scans(flow, main);
    let boundaries = if !scans.is_empty() {
        build_dynamic_boundaries(project, top, &scans, &flow.named, prefixes, node_listed)?
    } else {
        String::new()
    };
    let poly = polymorphic_section(flow, prefixes, |f| build_polymorphic_boundaries(project, f));
    let links = collect_synth_links(project, flow, main, prefixes);
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    let mut lines = if main {
        flow_lines(project, top, flow, prefixes, held)?
    } else {
        Vec::new()
    };
    if !links.is_empty() {
        lines.extend(["**Dynamic-dispatch links among your symbols**".into(),"(synthesized — the indirect hops grep/Read would reconstruct; the `@file:line` is the wiring site)".into(),String::new()]);
        lines.extend(links);
        lines.push(String::new());
    }
    lines.extend([boundaries, poly].into_iter().filter(|s| !s.is_empty()));
    if lines.is_empty() {
        if !main {
            flow.chain.clear();
            flow.call_sites.clear();
            flow.named.retain(|n| flow.precise_ids.contains(&n.id));
            flow.dynamic_named
                .retain(|n| flow.precise_ids.contains(&n.id));
            flow.unique_ids.retain(|id| flow.precise_ids.contains(id));
        }
        return Ok(String::new());
    }
    lines.push(if flow.named.len()<2 {"> Full source for these symbols is below.\n"} else {"> Full source for these symbols is below — the call flow among them, followed by their bodies."}.into());
    lines.push(String::new());
    Ok(lines.join("\n"))
}

fn flow_lines(
    project: &IndexedProject,
    top: &SparseTop,
    flow: &ExploreFlow,
    prefixes: Option<&[String]>,
    held: &dyn Fn(&str) -> bool,
) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    let mut previous = None;
    let mut number = 0;
    for step in &flow.chain {
        if !held(&step.node.file_path) {
            previous = None;
            continue;
        }
        if lines.is_empty() {
            lines.extend([
                "**Flow (call path among the symbols you queried)**".into(),
                String::new(),
            ]);
        }
        if let (Some(from), Some(edge)) = (previous, &step.edge) {
            let condition = super::flow_branch_label(project, top, from, edge)?;
            let when = if condition.is_empty() {
                String::new()
            } else {
                format!(" (when {condition})")
            };
            lines.push(format!(
                "   ↓ {}{when}{}",
                synth_edge_note(Some(edge), prefixes).unwrap_or_else(|| edge.kind.to_string()),
                flow_edge_marks(edge, from, &step.node)
            ));
        }
        number += 1;
        lines.push(format!(
            "{number}. {} ({}:{})",
            step.node.name, step.node.file_path, step.node.start_line
        ));
        previous = Some(&step.node);
    }
    if !lines.is_empty() {
        lines.push(String::new());
    }
    Ok(lines)
}

fn boundary_scans(flow: &ExploreFlow, main: bool) -> Vec<::shared::Node> {
    let path = flow
        .chain
        .iter()
        .map(|s| s.node.id.clone())
        .collect::<HashSet<_>>();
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
    scans
}

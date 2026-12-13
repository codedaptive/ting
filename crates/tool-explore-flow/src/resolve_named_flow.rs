//! Resolve bounded flow candidates before focus partitioning, using the fork's overload/container evidence.
use crate::{longest_named_chain, ExploreFlow};
use graph::graph::reader::GraphReader;
use shared::{NodeKind, Provenance};
use std::collections::HashSet;
use tool_explore_gather::{explore_query_tokens, is_precise_token};
use tool_support_lookup::find_all_symbols;
use tool_support_project::IndexedProject;
pub fn resolve_named_flow(
    project: &IndexedProject,
    query: &str,
    prefixes: Option<&[String]>,
) -> Result<ExploreFlow, String> {
    let mut flow = ExploreFlow { tokens: explore_query_tokens(query)?, ..Default::default() };
    if flow.tokens.len() < 2 {
        if let Some(e) = project.graph().take_error() {
            return Err(e.to_string());
        }
        return Ok(flow);
    }
    let pool = flow
        .tokens
        .iter()
        .flat_map(|t| t.split("::").flat_map(|s| s.split('.')).map(str::to_lowercase))
        .collect::<HashSet<_>>();
    for token in &flow.tokens {
        let hits = find_all_symbols(project, token).nodes;
        let family = hits
            .iter()
            .filter(|n| {
                matches!(n.kind, NodeKind::Method | NodeKind::Function | NodeKind::Component | NodeKind::Route)
            })
            .cloned()
            .collect::<Vec<_>>();
        let specific = family.len() <= 3;
        let picked = family
            .iter()
            .filter(|n| {
                specific || {
                    let parts = n.qualified_name.split("::").flat_map(|s| s.split('.')).collect::<Vec<_>>();
                    parts.len() >= 2 && pool.contains(&parts[parts.len() - 2].to_lowercase())
                }
            })
            .take(6)
            .cloned()
            .collect::<Vec<_>>();
        flow.families.push((token.clone(), family));
        flow.token_nodes.push((token.clone(), picked.iter().map(|n| n.id.clone()).collect()));
        for n in picked {
            if specific {
                flow.unique_ids.insert(n.id.clone());
            }
            if is_precise_token(token) {
                flow.precise_ids.insert(n.id.clone());
            }
            if let Some(old) = flow.named.iter_mut().find(|e| e.id == n.id) {
                *old = n;
            } else {
                flow.named.push(n);
            }
        }
        let mut token_dynamic = 0;
        for n in hits {
            if flow.dynamic_named.len() >= 12 || token_dynamic >= 4 {
                break;
            }
            if !matches!(n.kind, NodeKind::Constant | NodeKind::Variable | NodeKind::Field | NodeKind::Property)
                || flow.dynamic_named.iter().any(|e| e.id == n.id)
            {
                continue;
            }
            if project
                .graph()
                .incoming_edges(&n.id, &[])
                .into_iter()
                .chain(project.graph().outgoing_edges(&n.id, &[]))
                .any(|e| e.provenance == Some(Provenance::Heuristic))
            {
                if is_precise_token(token) {
                    flow.precise_ids.insert(n.id.clone());
                }
                flow.dynamic_named.push(n);
                token_dynamic += 1;
            }
        }
        if flow.named.len() > 40 {
            break;
        }
    }
    let ids = flow.named.iter().map(|n| n.id.clone()).collect::<HashSet<_>>();
    flow.chain = longest_named_chain(project.graph(), &flow.named, &ids);
    crate::focus_named_flow(&mut flow, prefixes);
    for pair in flow.chain.windows(2) {
        if let Some(line) = pair[1].edge.as_ref().and_then(|e| e.line).filter(|&line| line > 0) {
            flow.call_sites.entry(pair[0].node.id.clone()).or_insert(line);
        }
    }
    if let Some(e) = project.graph().take_error() {
        return Err(e.to_string());
    }
    Ok(flow)
}

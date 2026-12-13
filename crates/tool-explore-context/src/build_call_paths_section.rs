//! Short, query-anchored call chains from the selected context, with explicit synthesized hops.
use graph::graph::synthesized_hop::describe_synthesized_hop;
use graph::graph::traversal::Subgraph;
use shared::EdgeKind;
use std::collections::{HashMap, HashSet};
fn dfs(
    id: &str,
    path: &mut Vec<String>,
    seen: &mut HashSet<String>,
    adj: &HashMap<String, Vec<String>>,
    budget: &mut usize,
    chains: &mut Vec<Vec<String>>,
) {
    if *budget == 0 {
        return;
    }
    *budget -= 1;
    let next = adj.get(id).into_iter().flatten().filter(|id| !seen.contains(*id)).cloned().collect::<Vec<_>>();
    // Six nodes and two thousand visits bound dense-graph work, matching the fork.
    if next.is_empty() || path.len() >= 6 {
        if path.len() >= 3 {
            chains.push(path.clone());
        }
        return;
    }
    for id in next {
        seen.insert(id.clone());
        path.push(id.clone());
        dfs(&id, path, seen, adj, budget, chains);
        path.pop();
        seen.remove(&id);
    }
}
pub fn build_call_paths_section(sub: &Subgraph) -> String {
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    let mut sources = Vec::new();
    for e in &sub.edges {
        if e.kind == EdgeKind::Calls && sub.contains(&e.source) && sub.contains(&e.target) {
            if !adj.contains_key(&e.source) {
                sources.push(e.source.clone());
            }
            adj.entry(e.source.clone()).or_default().push(e.target.clone());
        }
    }
    if adj.is_empty() {
        return String::new();
    }
    let starts = if sub.roots.is_empty() {
        sources
    } else {
        sub.roots.iter().filter(|id| adj.contains_key(*id)).cloned().collect()
    };
    let mut chains = Vec::new();
    let mut budget = 2000;
    for id in starts.into_iter().take(5) {
        dfs(&id, &mut vec![id.clone()], &mut HashSet::from([id.clone()]), &adj, &mut budget, &mut chains);
    }
    let roots = sub.roots.iter().collect::<HashSet<_>>();
    let count = |c: &Vec<String>| c.iter().filter(|id| roots.contains(id)).count();
    chains.retain(|c| count(c) >= 2);
    chains.sort_by(|a, b| count(b).cmp(&count(a)).then(b.len().cmp(&a.len())));
    let mut kept: Vec<Vec<String>> = Vec::new();
    for chain in chains {
        let key = chain.join(">");
        if !kept.iter().any(|k| k.join(">").contains(&key)) {
            kept.push(chain);
        }
        if kept.len() >= 3 {
            break;
        }
    }
    if kept.is_empty() {
        return String::new();
    }
    let mut synthesized = HashMap::new();
    for e in &sub.edges {
        if e.kind != EdgeKind::Calls {
            continue;
        }
        if let Some(hop) = describe_synthesized_hop(Some(e)) {
            let at = hop.registered_at.as_ref().map_or(String::new(), |at| format!(" @{at}"));
            synthesized.insert((e.source.clone(), e.target.clone()), format!("{}{}{at}", hop.summary, hop.detail));
        }
    }
    let name = |id: &str| sub.get(id).map_or(id.to_string(), |n| n.name.clone());
    let mut has_synth = false;
    let mut lines = vec![
        String::new(),
        "## Call paths".into(),
        String::new(),
        "Execution flow among the key symbols (traced through the call graph):".into(),
        String::new(),
    ];
    for chain in kept {
        let mut text = name(&chain[0]);
        for pair in chain.windows(2) {
            if let Some(hop) = synthesized.get(&(pair[0].clone(), pair[1].clone())) {
                text.push_str(&format!(" →[{hop}] {}", name(&pair[1])));
                has_synth = true;
            } else {
                text.push_str(&format!(" → {}", name(&pair[1])));
            }
        }
        lines.push(format!("- {text}"));
    }
    lines.push(String::new());
    lines.push(if has_synth {"_Hops marked `[…]` are dynamic dispatch bridged by Ting (with the registration site); the rest are direct calls. node any symbol for its body._"} else {"_node any symbol above for its source + its own callers/callees._"}.into());
    format!("\n{}\n", lines.join("\n"))
}

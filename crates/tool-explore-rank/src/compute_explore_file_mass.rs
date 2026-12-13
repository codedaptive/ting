use crate::{compute_graph_relevance, ExploreFileGroup};
use std::collections::{HashMap, HashSet};
use tool_explore_gather::{is_c_member_type_edge, ExploreGather};

pub(crate) fn compute_explore_file_mass(
    g: &ExploreGather,
    all: &[ExploreFileGroup],
) -> (HashSet<String>, HashMap<String, f64>, f64) {
    let entries = g.subgraph.roots.iter().chain(&g.named_ids).cloned().collect::<HashSet<_>>();
    let damped = all
        .iter()
        .filter(|f| f.meta.ambient_declaration && !g.named_type_files.contains(&f.path))
        .map(|f| f.path.clone())
        .collect::<HashSet<_>>();
    let filtered_seeds = entries
        .iter()
        .filter(|id| !g.subgraph.get(id).is_some_and(|n| damped.contains(&n.file_path)))
        .cloned()
        .collect::<HashSet<_>>();
    let ids = g.subgraph.nodes().iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    let flow_edges = g
        .subgraph
        .edges
        .iter()
        .filter(|e| !g.subgraph.get(&e.source).is_some_and(|n| is_c_member_type_edge(n, e.kind)))
        .cloned()
        .collect::<Vec<_>>();
    let node_mass = compute_graph_relevance(
        &ids,
        &flow_edges,
        if filtered_seeds.is_empty() { &entries } else { &filtered_seeds },
    );
    let mut masses: HashMap<String, f64> = HashMap::new();
    for n in g.subgraph.nodes() {
        *masses.entry(n.file_path.clone()).or_default() += node_mass.get(&n.id).copied().unwrap_or(0.0);
    }
    for f in all {
        if let Some(m) = masses.get_mut(&f.path) {
            *m *= f.meta.penalty;
        }
    }
    let max_graph = masses.values().copied().fold(0.0, f64::max);
    (entries, masses, max_graph)
}

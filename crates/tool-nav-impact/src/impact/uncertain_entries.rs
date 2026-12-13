//! `uncertain_entries`: the impact entries reached only through uncertain edges.

use std::collections::{HashMap, HashSet};

use ::graph::graph::traversal::Subgraph;
use ::shared::{EdgeKind, Node};
use ::tool_support::queries_shared::mark_edge;

/// The ids of the nodes of `radii` that no radius root reaches through unmarked radius edges (SPEC-codegraph-server
/// rules 49 and 50): an edge is marked when `mark_edge`, judged from its source's file to its target's, gives name
/// only or low confidence. Edges are walked the way `get_impact_radius` collects them: a `contains` edge from the
/// container to its member, every other kind from its target to its source (the dependent). Roots are never in the
/// set, and a node one radius reaches unmarked is not in it whatever the other radii say.
pub(crate) fn uncertain_entries(radii: &[Subgraph]) -> HashSet<String> {
    let file_of = |id: &str| radii.iter().find_map(|radius| radius.get(id)).map(|node: &Node| node.file_path.as_str());
    let mut certain_steps: HashMap<&str, Vec<&str>> = HashMap::new();
    for edge in radii.iter().flat_map(|radius| &radius.edges) {
        let marks = mark_edge(edge.kind, edge.metadata.as_ref(), file_of(&edge.source), file_of(&edge.target));
        if marks.name_only || marks.low_confidence {
            continue;
        }
        let (from, to) = match edge.kind {
            EdgeKind::Contains => (edge.source.as_str(), edge.target.as_str()),
            _ => (edge.target.as_str(), edge.source.as_str()),
        };
        certain_steps.entry(from).or_default().push(to);
    }
    let mut reached: HashSet<&str> = radii.iter().flat_map(|radius| radius.roots.iter().map(String::as_str)).collect();
    let mut frontier: Vec<&str> = reached.iter().copied().collect();
    while let Some(from) = frontier.pop() {
        for &to in certain_steps.get(from).into_iter().flatten() {
            if reached.insert(to) {
                frontier.push(to);
            }
        }
    }
    radii
        .iter()
        .flat_map(Subgraph::nodes)
        .filter(|node| !reached.contains(node.id.as_str()))
        .map(|node| node.id.clone())
        .collect()
}

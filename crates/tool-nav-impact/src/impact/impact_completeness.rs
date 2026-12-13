//! `impact_completeness`: whether an impact answer may be missing edges.

use std::collections::HashSet;

use ::graph::graph::traversal::{GraphTraverser, Subgraph};
use ::shared::Node;
use ::tool_support::completeness::{nodes_completeness, Completeness};
use ::tool_support::project::IndexedProject;
use ::tool_support::queries_shared::is_candidate_edge;

/// The reasons an impact answer over `radii` may be missing edges (SPEC-codegraph-server rule 46): the public
/// answer-level judge, public so the MCP impact answer and a CLI impact form can print the same completeness line
/// (rule 45). `radii` is each definition node's `get_impact_radius(id, depth)`. It is judged by
/// `nodes_completeness` over every node of every radius, with the radius edges bound by name only, each edge once,
/// for `name-only`, and `cut-short` by the depth when walking one more hop from any definition reaches more nodes.
/// `incomplete-index` and `stale` are added when the answer finishes (`Completeness::add_state` in
/// `one_state_text` and `one_state_json`).
pub fn impact_completeness(
    project: &IndexedProject,
    traverser: &GraphTraverser,
    radii: &[Subgraph],
    depth: u32,
) -> Completeness {
    let cut_short = radii.iter().any(|radius| {
        radius.roots.iter().any(|root| traverser.get_impact_radius(root, depth.saturating_add(1)).len() > radius.len())
    });
    let cut_words = cut_short.then(|| format!("depth {depth}"));
    nodes_completeness(project, radii.iter().flat_map(Subgraph::nodes), name_only_edges(radii), cut_words.as_deref())
}

/// How many distinct radius edges `is_candidate_edge` marks, each judged from its source's file to its target's.
fn name_only_edges(radii: &[Subgraph]) -> usize {
    let file_of = |id: &str| radii.iter().find_map(|radius| radius.get(id)).map(|node: &Node| node.file_path.as_str());
    let mut seen = HashSet::new();
    radii
        .iter()
        .flat_map(|radius| &radius.edges)
        .filter(|edge| seen.insert((&edge.source, &edge.target, edge.kind, edge.line, edge.column)))
        .filter(|edge| is_candidate_edge(edge.kind, edge.metadata.as_ref(), file_of(&edge.source), file_of(&edge.target)))
        .count()
}

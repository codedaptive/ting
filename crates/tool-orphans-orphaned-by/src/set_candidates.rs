//! `set_candidates`: the symbols one orphaned-by step judges (server spec rule 61).
//!
//! It reads the index's graph, so it has no unit test. The integration tests in
//! crates/tessera/tests/tools/xiu_orphaned_by.rs prove it.

use ::graph::graph::reader::GraphReader;
use ::shared::Node;
use std::collections::HashSet;

/// The ids of the targets of every edge out of a set member or out of a symbol of its file whose lines lie inside
/// the member's, each once, first seen first. `find_orphaned_by` drops those in the set or inside it.
pub(super) fn set_candidates(graph: &dyn GraphReader, set: &[Node]) -> Vec<String> {
    let mut sources: Vec<String> = Vec::new();
    let mut seen = HashSet::new();
    for member in set {
        for n in graph.nodes_by_file(&member.file_path) {
            if member.start_line <= n.start_line && n.end_line <= member.end_line && seen.insert(n.id.clone()) {
                sources.push(n.id);
            }
        }
    }
    let mut seen = HashSet::new();
    graph
        .outgoing_edges_from(&sources, &[])
        .into_iter()
        .map(|edge| edge.target)
        .filter(|target| seen.insert(target.clone()))
        .collect()
}

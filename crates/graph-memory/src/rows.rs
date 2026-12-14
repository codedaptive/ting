//! Row filters of the in-memory reader that need the graph: a filtered node list and the cross-file paths of a
//! file's edges.

use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::Node;

use graph_reader::GraphReader;
use super::in_memory_graph::InMemoryGraph;
use super::sql_order::push_distinct;

/// The held nodes `keep` accepts, in the order held.
pub(super) fn nodes_where(graph: &InMemoryGraph, keep: impl Fn(&Node) -> bool) -> Vec<Node> {
    graph.nodes.iter().filter(|n| keep(n)).cloned().collect()
}

/// Distinct files at the far end of the edges of `file_path`'s nodes, `contains` and the file itself left out:
/// the targets' files when `outgoing`, else the sources'. First seen over the file's nodes in `nodes_by_file`
/// order, each node's edges by kind text, then in the order held. The fork's `SELECT DISTINCT` has no `ORDER BY`
/// and walks its `(source, kind)` / `(target, kind)` indexes, so one node's edges come in kind order and, within
/// a kind, by rowid. The order held stands in for rowid: `InMemoryGraph::new` keeps the first of duplicate edges,
/// as the store's unique index does. Byte order of the kind text is what SQLite's BINARY collation compares.
pub(super) fn cross_file_paths(
    graph: &InMemoryGraph,
    file_path: &str,
    outgoing: bool,
) -> Vec<String> {
    let mut out = Vec::new();
    for node in graph.nodes_by_file(file_path) {
        let mut edges: Vec<&Edge> = graph
            .edges
            .iter()
            .filter(|e| (if outgoing { &e.source } else { &e.target }) == &node.id)
            .filter(|e| e.kind != EdgeKind::Contains)
            .collect();
        edges.sort_by_key(|e| e.kind.as_str());
        for edge in edges {
            let far = if outgoing { &edge.target } else { &edge.source };
            if let Some(far_node) = graph.nodes.iter().find(|n| &n.id == far) {
                if far_node.file_path != file_path {
                    push_distinct(&mut out, &far_node.file_path);
                }
            }
        }
    }
    out
}

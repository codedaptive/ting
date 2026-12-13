//! `inbound_file_edges`: the edges from other files into one file's symbols, the steps the affected walk takes.

use ::graph::graph::reader::GraphReader;
use ::shared::{Edge, EdgeKind, Node};

/// The edges of every kind but `contains` into the nodes of `file` (`nodes_by_file`, `incoming_edges_to`) whose
/// source node lies in another file, each with that source node's file and its target node: the edges `file`'s
/// dependents are read from (`dependent_file_paths`). An edge whose source node is not in the graph is left out.
/// Ordered by target node as `nodes_by_file` orders them, then by source file, source id, kind, line and column, so
/// the answer does not depend on the order the store gives them in.
pub(super) fn inbound_file_edges(graph: &dyn GraphReader, file: &str) -> Vec<(Edge, String, Node)> {
    let targets = graph.nodes_by_file(file);
    let ids: Vec<String> = targets.iter().map(|node| node.id.clone()).collect();
    let edges: Vec<Edge> =
        graph.incoming_edges_to(&ids, &[]).into_iter().filter(|edge| edge.kind != EdgeKind::Contains).collect();
    let source_ids: Vec<String> = edges.iter().map(|edge| edge.source.clone()).collect();
    let sources = graph.nodes_by_ids(&source_ids);
    let mut inbound: Vec<(usize, Edge, String)> = edges
        .into_iter()
        .filter_map(|edge| {
            let source_file = sources.get(&edge.source)?.file_path.clone();
            let at = targets.iter().position(|node| node.id == edge.target)?;
            (source_file != file).then_some((at, edge, source_file))
        })
        .collect();
    inbound.sort_by(|(a_at, a, a_file), (b_at, b, b_file)| {
        (a_at, a_file, &a.source, a.kind.as_str(), a.line, a.column)
            .cmp(&(b_at, b_file, &b.source, b.kind.as_str(), b.line, b.column))
    });
    inbound.into_iter().map(|(at, edge, source_file)| (edge, source_file, targets[at].clone())).collect()
}

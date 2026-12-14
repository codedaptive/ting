//! `InMemoryGraph::new`.

use shared_model::Edge;
use shared_model::FileRecord;
use shared_model::Node;

use super::in_memory_graph::InMemoryGraph;

impl InMemoryGraph {
    /// A graph of these nodes, edges and files.
    pub fn new(nodes: Vec<Node>, edges: Vec<Edge>, files: Vec<FileRecord>) -> InMemoryGraph {
        let mut kept_nodes: Vec<Node> = Vec::with_capacity(nodes.len());
        for node in nodes {
            match kept_nodes.iter_mut().find(|n| n.id == node.id) {
                Some(slot) => *slot = node,
                None => kept_nodes.push(node),
            }
        }
        let mut kept_edges: Vec<Edge> = Vec::with_capacity(edges.len());
        for edge in edges {
            let same = |e: &Edge| {
                e.source == edge.source
                    && e.target == edge.target
                    && e.kind == edge.kind
                    && e.line == edge.line
                    && e.column == edge.column
            };
            if !kept_edges.iter().any(same) {
                kept_edges.push(edge);
            }
        }
        InMemoryGraph {
            nodes: kept_nodes,
            edges: kept_edges,
            files,
        }
    }
}

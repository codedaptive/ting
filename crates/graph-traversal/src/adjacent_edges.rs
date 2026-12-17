//! The edges a BFS or DFS step follows from one node.

use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use graph_reader::GraphReader;

use super::traversal_options::TraversalDirection;

/// Edges of `kinds` (empty: every kind) at `node_id` in `direction`; `Both` lists outgoing before incoming.
pub(super) fn adjacent_edges(
    reader: &dyn GraphReader,
    node_id: &str,
    direction: TraversalDirection,
    kinds: &[EdgeKind],
) -> Vec<Edge> {
    match direction {
        TraversalDirection::Outgoing => reader.outgoing_edges(node_id, kinds),
        TraversalDirection::Incoming => reader.incoming_edges(node_id, kinds),
        TraversalDirection::Both => {
            let mut edges = reader.outgoing_edges(node_id, kinds);
            edges.extend(reader.incoming_edges(node_id, kinds));
            edges
        }
    }
}

/// The node at the other end of `edge` from `node_id`.
pub(super) fn other_end<'e>(edge: &'e Edge, node_id: &str) -> &'e str {
    if edge.source == node_id {
        &edge.target
    } else {
        &edge.source
    }
}

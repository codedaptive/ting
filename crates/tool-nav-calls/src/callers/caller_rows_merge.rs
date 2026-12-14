//! `CallerRows::merge`.

use shared_model::Edge;
use shared_model::Node;

use super::caller_rows::CallerRows;

impl CallerRows {
    /// Merges `nodes`, `edges` and the `recursive` ids into these rows: a node already held by id is replaced in
    /// place, an edge already held at the same site is replaced in place, anything else is appended.
    pub(crate) fn merge(&mut self, nodes: &[Node], edges: &[Edge], recursive: impl IntoIterator<Item = String>) {
        for node in nodes {
            match self.nodes.iter_mut().find(|kept| kept.id == node.id) {
                Some(kept) => *kept = node.clone(),
                None => self.nodes.push(node.clone()),
            }
        }
        for edge in edges {
            match self.edges.iter_mut().find(|kept| same_site(kept, edge)) {
                Some(kept) => *kept = edge.clone(),
                None => self.edges.push(edge.clone()),
            }
        }
        self.recursive.extend(recursive);
    }
}

/// Call sites are distinct by endpoints, kind and position; metadata and provenance do not distinguish them.
fn same_site(a: &Edge, b: &Edge) -> bool {
    a.source == b.source && a.target == b.target && a.kind == b.kind && a.line == b.line && a.column == b.column
}

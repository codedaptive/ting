//! The edges and pending references a supertype walk follows.
use super::StoreContext;
use shared_model::{EdgeKind, Node, ReferenceKind};
/// The edges a supertype walk follows (the fork's `RESOLUTION_READ_EDGE_KINDS`).
const SUPERTYPE_KINDS: [EdgeKind; 2] = [EdgeKind::Extends, EdgeKind::Implements];

/// The references that name a supertype.
const SUPERTYPE_REFERENCES: [ReferenceKind; 2] = [
    ReferenceKind::Edge(EdgeKind::Extends),
    ReferenceKind::Edge(EdgeKind::Implements),
];

impl StoreContext<'_> {
    /// The targets of the stored `extends`/`implements` edges, in the store's edge order (kind, target, line,
    /// column, as the fork's `getOutgoingEdges`); a target the store does not hold is left out. A failed read
    /// answers empty.
    pub(super) fn read_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.memoized("get_supertype_nodes", node_id, |m| &mut m.supertype_nodes, || {
            let edges = self.read("edges_out", || self.store.edges_out(node_id, &SUPERTYPE_KINDS))?;
            let mut nodes = Vec::with_capacity(edges.len());
            for e in &edges {
                nodes.extend(self.read("node_by_id", || self.store.node_by_id(&e.target))?);
            }
            Ok(nodes)
        })
    }

    /// The names of the node's stored `extends`/`implements` references, sorted, each once (the fork's
    /// `getUnresolvedReferenceSourcesNamed`, a `SELECT DISTINCT` with no status filter). They are the unresolved
    /// ones because the store driver deletes a reference's row once it resolves; a prerequisite a running pass has
    /// not tried yet is listed too, as in the fork.
    pub(super) fn read_unresolved_supertype_names(&self, node_id: &str) -> Vec<String> {
        self.memoized("get_unresolved_supertype_names", node_id, |m| &mut m.supertype_names, || {
            let rows = self.read("references_from", || {
                self.store.references_from(node_id, &SUPERTYPE_REFERENCES)
            })?;
            let mut names: Vec<String> = rows.into_iter().map(|r| r.reference_name).collect();
            names.sort();
            names.dedup();
            Ok(names)
        })
    }

}

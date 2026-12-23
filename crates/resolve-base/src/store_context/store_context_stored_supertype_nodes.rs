use super::{ContextReads, StoreContext};
use ::shared::EdgeKind;
use ::shared::Node;

const SUPERTYPE_KINDS: [EdgeKind; 2] = [EdgeKind::Extends, EdgeKind::Implements];

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_supertype_nodes(&self, node_id: &str) -> Vec<Node> {
        self.memoized("get_supertype_nodes", node_id, |m| &mut m.supertype_nodes, || {
            let edges = self.read("edges_out", || self.store.edges_out(node_id, &SUPERTYPE_KINDS))?;
            let mut nodes = Vec::with_capacity(edges.len());
            for e in &edges {
                nodes.extend(self.read("node_by_id", || self.store.node_by_id(&e.target))?);
            }
            Ok(nodes)
        })
    }
}

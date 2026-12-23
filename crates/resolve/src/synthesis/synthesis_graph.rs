use std::collections::BTreeSet;

use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

pub trait SynthesisGraph {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node>;
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Vec<Edge> {
        ids.iter().flat_map(|id| self.edges_in(id, kinds)).collect()
    }

    fn node_by_id(&self, id: &str) -> Option<Node>;
    fn nodes_by_ids(&self, ids: &[&str]) -> Vec<Node> {
        ids.iter().filter_map(|id| self.node_by_id(id)).collect()
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node>;
    fn file_languages(&self) -> BTreeSet<Language>;
    fn failed_references_from_nodes(&self, _ids: &[&str], _kinds: &[ReferenceKind]) -> Vec<UnresolvedReference> {
        Vec::new()
    }
}

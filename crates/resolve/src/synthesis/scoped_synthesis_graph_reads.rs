use std::collections::BTreeSet;

use super::{ScopedSynthesisGraph, SynthesisGraph};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

impl SynthesisGraph for ScopedSynthesisGraph<'_> {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.nodes.iter().filter(|node| node.kind == kind).cloned().collect()
    }

    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.inner.edges_out(id, kinds)
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.inner.edges_in(id, kinds)
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.node_by_id(id)
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.nodes_by_name(name)
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.inner.file_languages()
    }

    fn failed_references_from_nodes(
        &self,
        ids: &[&str],
        kinds: &[ReferenceKind],
    ) -> Vec<UnresolvedReference> {
        self.inner.failed_references_from_nodes(ids, kinds)
    }
}

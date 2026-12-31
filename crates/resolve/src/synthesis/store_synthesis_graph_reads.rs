use std::collections::BTreeSet;

use super::{StoreSynthesisGraph, SynthesisGraph};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

impl SynthesisGraph for StoreSynthesisGraph<'_> {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.keep(self.store.nodes_by_kind(kind))
    }

    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.keep(self.store.edges_out(id, kinds))
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.keep(self.store.edges_in(id, kinds))
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Vec<Edge> {
        self.keep(self.store.edges_into(ids, kinds))
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.keep(self.store.node_by_id(id))
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Vec<Node> {
        self.keep(self.store.nodes_by_ids(ids))
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.keep(self.store.nodes_by_name(name))
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.keep(self.store.file_language_counts())
            .into_iter()
            .filter_map(|(language, count)| (count > 0).then_some(language))
            .collect()
    }

    fn failed_references_from_nodes(&self, ids: &[&str], kinds: &[ReferenceKind]) -> Vec<UnresolvedReference> {
        self.keep(self.store.failed_references_from_nodes(ids, kinds))
    }
}

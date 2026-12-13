//! Public Store reads in the synthesis passes' query order (fork 4fdda779, callback-synthesizer.ts).

use std::collections::BTreeSet;

use crate::store_synthesis_graph::StoreSynthesisGraph;
use crate::synthesis_graph::SynthesisGraph;
use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

impl SynthesisGraph for StoreSynthesisGraph<'_> {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.errors.keep(self.store.nodes_by_kind(kind))
    }

    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.errors.keep(self.store.edges_out(id, kinds))
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.errors.keep(self.store.edges_in(id, kinds))
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.errors.keep(self.store.node_by_id(id))
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.errors.keep(self.store.nodes_by_name(name))
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.errors.keep(self.store.all_files())
            .into_iter()
            .map(|file| file.language)
            .collect()
    }

    fn failed_references_from_nodes(&self, ids: &[&str], kinds: &[ReferenceKind]) -> Vec<UnresolvedReference> {
        self.errors.keep(self.store.failed_references_from_nodes(ids, kinds))
    }
}

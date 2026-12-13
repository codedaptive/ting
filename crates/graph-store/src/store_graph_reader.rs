//! `GraphReader` for `StoreGraph`: each read is the store's read of the same fork query, its error settled to the
//! neutral result (see `StoreGraph`).

use std::collections::HashMap;

use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use graph_reader::GraphReader;

use super::batch_order::in_id_order;
use super::cross_file_paths::cross_file_paths;
use super::store_graph::StoreGraph;

/// `ids` as the `&str` list the store's batch reads take.
fn as_strs(ids: &[String]) -> Vec<&str> {
    ids.iter().map(String::as_str).collect()
}

impl GraphReader for StoreGraph {
    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.settle(self.store.node_by_id(id), None)
    }

    fn nodes_by_ids(&self, ids: &[String]) -> HashMap<String, Node> {
        let nodes = self.settle(self.store.nodes_by_ids(&as_strs(ids)), Vec::new());
        nodes.into_iter().map(|n| (n.id.clone(), n)).collect()
    }

    fn outgoing_edges(&self, source: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.settle(self.store.edges_out(source, kinds), Vec::new())
    }

    fn incoming_edges(&self, target: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.settle(self.store.edges_in(target, kinds), Vec::new())
    }

    fn outgoing_edges_from(&self, sources: &[String], kinds: &[EdgeKind]) -> Vec<Edge> {
        let ids = as_strs(sources);
        let mut edges = self.settle(self.store.edges_out_of(&ids, kinds), Vec::new());
        in_id_order(&mut edges, &ids, true);
        edges
    }

    fn incoming_edges_to(&self, targets: &[String], kinds: &[EdgeKind]) -> Vec<Edge> {
        let ids = as_strs(targets);
        let mut edges = self.settle(self.store.edges_into(&ids, kinds), Vec::new());
        in_id_order(&mut edges, &ids, false);
        edges
    }

    fn nodes_by_file(&self, file_path: &str) -> Vec<Node> {
        self.settle(self.store.nodes_by_file(file_path), Vec::new())
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.settle(self.store.nodes_by_name(name), Vec::new())
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.settle(self.store.nodes_by_kind(kind), Vec::new())
    }

    fn all_files(&self) -> Vec<FileRecord> {
        self.settle(self.store.all_files(), Vec::new())
    }

    fn has_files_of_language(&self, language: Language) -> bool {
        // The counts list only languages that have files, one indexed COUNT each.
        let counts = self.settle(self.store.file_language_counts(), Vec::new());
        counts.iter().any(|(l, n)| *l == language && *n > 0)
    }

    fn dependency_file_paths(&self, file_path: &str) -> Vec<String> {
        cross_file_paths(self, file_path, true)
    }

    fn dependent_file_paths(&self, file_path: &str) -> Vec<String> {
        cross_file_paths(self, file_path, false)
    }

    fn cobol_includes_by_member(&self, member: &str, limit: usize) -> Vec<Node> {
        // The fork seeks its lower(name) index and filters kind and language; `nodes_by_lower_name` is that seek,
        // in the same file, line, id order, so filtering and truncating here gives the same rows.
        let named = self.settle(self.store.nodes_by_lower_name(member), Vec::new());
        named
            .into_iter()
            .filter(|n| n.kind == NodeKind::Import && n.language == Language::Cobol)
            .take(limit)
            .collect()
    }

    fn cobol_files_by_stem(&self, member: &str) -> Vec<Node> {
        self.settle(self.store.cobol_files_by_stem(member), Vec::new())
    }

    fn node_count(&self) -> usize {
        self.settle(self.store.counts().map(|c| c.nodes), 0)
    }

    fn edge_count(&self) -> usize {
        self.settle(self.store.counts().map(|c| c.edges), 0)
    }

    fn node_count_by_kind(&self, kind: NodeKind) -> usize {
        let counts = self.settle(self.store.node_kind_counts(), Vec::new());
        counts
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(0, |(_, n)| *n)
    }

    fn edge_count_by_kind(&self, kind: EdgeKind) -> usize {
        let counts = self.settle(self.store.edge_kind_counts(), Vec::new());
        counts
            .iter()
            .find(|(k, _)| *k == kind)
            .map_or(0, |(_, n)| *n)
    }
}

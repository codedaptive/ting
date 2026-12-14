//! `GraphReader` for `InMemoryGraph`: each read filters the held rows and sorts them as the fork's SQL does.

use std::collections::HashMap;

use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::FileRecord;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

use graph_reader::GraphReader;
use super::in_memory_graph::InMemoryGraph;
use super::rows::{cross_file_paths, nodes_where};
use super::sql_order::{
    kind_passes, sort_by_file_line_id, sort_incoming, sort_outgoing, unique_ids,
};

impl GraphReader for InMemoryGraph {
    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.nodes.iter().find(|n| n.id == id).cloned()
    }

    fn nodes_by_ids(&self, ids: &[String]) -> HashMap<String, Node> {
        ids.iter()
            .filter_map(|id| self.node_by_id(id).map(|n| (id.clone(), n)))
            .collect()
    }

    fn outgoing_edges(&self, source: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        let keep = |e: &&Edge| e.source == source && kind_passes(kinds, e.kind);
        let mut out: Vec<Edge> = self.edges.iter().filter(keep).cloned().collect();
        sort_outgoing(&mut out);
        out
    }

    fn incoming_edges(&self, target: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        let keep = |e: &&Edge| e.target == target && kind_passes(kinds, e.kind);
        let mut out: Vec<Edge> = self.edges.iter().filter(keep).cloned().collect();
        sort_incoming(&mut out);
        out
    }

    fn outgoing_edges_from(&self, sources: &[String], kinds: &[EdgeKind]) -> Vec<Edge> {
        let ids = unique_ids(sources);
        ids.into_iter()
            .flat_map(|id| self.outgoing_edges(id, kinds))
            .collect()
    }

    fn incoming_edges_to(&self, targets: &[String], kinds: &[EdgeKind]) -> Vec<Edge> {
        let ids = unique_ids(targets);
        ids.into_iter()
            .flat_map(|id| self.incoming_edges(id, kinds))
            .collect()
    }

    fn nodes_by_file(&self, file_path: &str) -> Vec<Node> {
        let mut out = nodes_where(self, |n| n.file_path == file_path);
        out.sort_by(|a, b| (a.start_line, &a.id).cmp(&(b.start_line, &b.id)));
        out
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        let mut out = nodes_where(self, |n| n.name == name);
        sort_by_file_line_id(&mut out);
        out
    }

    fn nodes_by_kind(&self, kind: NodeKind) -> Vec<Node> {
        let mut out = nodes_where(self, |n| n.kind == kind);
        sort_by_file_line_id(&mut out);
        out
    }

    fn all_files(&self) -> Vec<FileRecord> {
        let mut out = self.files.clone();
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }

    fn has_files_of_language(&self, language: Language) -> bool {
        self.files.iter().any(|f| f.language == language)
    }

    fn dependency_file_paths(&self, file_path: &str) -> Vec<String> {
        cross_file_paths(self, file_path, true)
    }

    fn dependent_file_paths(&self, file_path: &str) -> Vec<String> {
        cross_file_paths(self, file_path, false)
    }

    fn cobol_includes_by_member(&self, member: &str, limit: usize) -> Vec<Node> {
        let wanted = member.to_ascii_lowercase();
        let mut out = nodes_where(self, |n| {
            n.kind == NodeKind::Import
                && n.language == Language::Cobol
                && n.name.to_ascii_lowercase() == wanted
        });
        sort_by_file_line_id(&mut out);
        out.truncate(limit);
        out
    }

    fn cobol_files_by_stem(&self, member: &str) -> Vec<Node> {
        let stem = member.to_ascii_lowercase();
        let (low, high) = (format!("{stem}."), format!("{stem}/"));
        let mut out = nodes_where(self, |n| {
            let name = n.name.to_ascii_lowercase();
            n.kind == NodeKind::File && n.language == Language::Cobol && name >= low && name < high
        });
        out.sort_by(|a, b| a.file_path.cmp(&b.file_path));
        out
    }

    fn node_count(&self) -> usize {
        self.nodes.len()
    }

    fn edge_count(&self) -> usize {
        self.edges.len()
    }

    fn node_count_by_kind(&self, kind: NodeKind) -> usize {
        self.nodes.iter().filter(|n| n.kind == kind).count()
    }

    fn edge_count_by_kind(&self, kind: EdgeKind) -> usize {
        self.edges.iter().filter(|e| e.kind == kind).count()
    }
}

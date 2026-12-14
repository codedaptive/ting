//! `GraphReader`: what the graph algorithms read from an index.

use std::collections::HashMap;

use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::FileRecord;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// The reads the graph algorithms need, each one the fork's `QueryBuilder` method of the same meaning
/// (src/db/queries.ts). An empty `kinds` slice means every edge kind. Where an order is given it is the fork's SQL
/// `ORDER BY`, compared byte-wise as SQLite's BINARY collation does (a missing line or column sorts first); the
/// algorithms' result order depends on it, so every implementation keeps it.
pub trait GraphReader {
    /// The node with this id.
    fn node_by_id(&self, id: &str) -> Option<Node>;
    /// The nodes with these ids, keyed by id; an id with no node is absent.
    fn nodes_by_ids(&self, ids: &[String]) -> HashMap<String, Node>;
    /// Edges out of `source`, ordered by kind text, target, line, column.
    fn outgoing_edges(&self, source: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    /// Edges into `target`, ordered by kind text, source, line, column.
    fn incoming_edges(&self, target: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    /// Edges out of any of `sources` (each id once). No order is promised.
    fn outgoing_edges_from(&self, sources: &[String], kinds: &[EdgeKind]) -> Vec<Edge>;
    /// Edges into any of `targets` (each id once). No order is promised.
    fn incoming_edges_to(&self, targets: &[String], kinds: &[EdgeKind]) -> Vec<Edge>;
    /// Nodes in one file, ordered by start line, id.
    fn nodes_by_file(&self, file_path: &str) -> Vec<Node>;
    /// Nodes with this exact name, ordered by file path, start line, id.
    fn nodes_by_name(&self, name: &str) -> Vec<Node>;
    /// Nodes of one kind, ordered by file path, start line, id.
    fn nodes_by_kind(&self, kind: NodeKind) -> Vec<Node>;
    /// Every tracked file, ordered by path.
    fn all_files(&self) -> Vec<FileRecord>;
    /// Whether any tracked file is in this language.
    fn has_files_of_language(&self, language: Language) -> bool;
    /// Distinct paths of the files `file_path` depends on: targets of its nodes' edges of every kind but
    /// `contains`, in other files.
    fn dependency_file_paths(&self, file_path: &str) -> Vec<String>;
    /// Distinct paths of the files that depend on `file_path`: sources of edges of every kind but `contains` into
    /// its nodes, from other files.
    fn dependent_file_paths(&self, file_path: &str) -> Vec<String>;
    /// COBOL `import` nodes (copybook includes) whose name equals `member` ignoring ASCII case, ordered by file
    /// path, start line, id, at most `limit`.
    fn cobol_includes_by_member(&self, member: &str, limit: usize) -> Vec<Node>;
    /// COBOL `file` nodes whose ASCII-lowercased name sorts in `[member + ".", member + "/")` (lowercased): the
    /// files whose basename stem is `member`. Ordered by file path.
    fn cobol_files_by_stem(&self, member: &str) -> Vec<Node>;
    /// Number of nodes.
    fn node_count(&self) -> usize;
    /// Number of edges.
    fn edge_count(&self) -> usize;
    /// Number of nodes of one kind.
    fn node_count_by_kind(&self, kind: NodeKind) -> usize;
    /// Number of edges of one kind.
    fn edge_count_by_kind(&self, kind: EdgeKind) -> usize;
}

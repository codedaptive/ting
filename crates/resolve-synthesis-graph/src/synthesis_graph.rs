//! The graph reads used by synthesis (fork 4fdda779, callback-synthesizer.ts's QueryBuilder reads).

use std::collections::BTreeSet;

use ::shared_model::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

/// Read-only graph surface for the fork's synthesis passes (4fdda779).
pub trait SynthesisGraph {
    /// Nodes ordered by file path, start line and id (4fdda779, getNodesByKind).
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node>;
    /// Outgoing edges ordered by kind, target, line and column; no kinds means all (4fdda779).
    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    /// Incoming edges ordered by kind, source, line and column; no kinds means all (4fdda779).
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge>;
    /// The node with this id, if present (4fdda779, getNodeById).
    fn node_by_id(&self, id: &str) -> Option<Node>;
    /// Exact-name matches ordered by file path, start line and id (4fdda779, getNodesByName).
    fn nodes_by_name(&self, name: &str) -> Vec<Node>;
    /// Distinct languages of file records, including files without nodes (4fdda779).
    fn file_languages(&self) -> BTreeSet<Language>;
    /// Failed unresolved rows held by any of `ids`, of any of `kinds`, ordered by node id then row id (4fdda779,
    /// queries.ts:3721-3750, getUnresolvedReferencesFromNodes, as callback-synthesizer.ts:1227 calls it for
    /// `extends`). The fork reads every status; this reads status `failed`, which after resolution is every row (a
    /// cold build of go-chi holds 5037 failed rows and no other). The default answers no rows, for graphs that hold
    /// no references.
    fn failed_references_from_nodes(&self, _ids: &[&str], _kinds: &[ReferenceKind]) -> Vec<UnresolvedReference> {
        Vec::new()
    }
}

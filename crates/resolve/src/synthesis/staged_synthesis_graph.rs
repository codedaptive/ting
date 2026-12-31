//! The synthesis stage: the stored graph without its synthesized edges, plus the edges the Go pre-passes staged
//! (fork 4fdda779, db/synthesis-stage.ts:6, :20-41). One file holds the type, its one `impl SynthesisGraph` block and
//! the private helpers that block alone uses.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use super::{is_synthesized_edge, SynthesisGraph};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

/// A private edge overlay over `inner` (4fdda779, db/synthesis-stage.ts:8-41): edge reads hide every stored edge a
/// synthesis made and add `staged`, so a pass sees what a cold build sees plus the prerequisites staged before it.
pub(crate) struct StagedSynthesisGraph<'a> {
    /// The graph the passes read (the store, in a build).
    pub(super) inner: &'a dyn SynthesisGraph,
    /// Prerequisite edges, in the order they were staged.
    pub(super) staged: Vec<Edge>,
}

impl SynthesisGraph for StagedSynthesisGraph<'_> {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.inner.nodes_of_kind(kind)
    }

    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        let staged = self.staged.iter().filter(|edge| edge.source == id);
        let mut edges = overlay(self.inner.edges_out(id, kinds), staged, kinds);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.target, &b.target));
        edges
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        let staged = self.staged.iter().filter(|edge| edge.target == id);
        let mut edges = overlay(self.inner.edges_in(id, kinds), staged, kinds);
        edges.sort_by(|a, b| by_kind_then(a, b, &a.source, &b.source));
        edges
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Vec<Edge> {
        let targets: std::collections::HashSet<_> = ids.iter().copied().collect();
        let staged = self.staged.iter().filter(|edge| targets.contains(edge.target.as_str()));
        overlay(self.inner.edges_into(ids, kinds), staged, kinds)
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.node_by_id(id)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Vec<Node> {
        self.inner.nodes_by_ids(ids)
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.inner.nodes_by_name(name)
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.inner.file_languages()
    }

    /// Staged edges are edges, never references, so the inner graph's rows are the answer.
    fn failed_references_from_nodes(&self, ids: &[&str], kinds: &[ReferenceKind]) -> Vec<UnresolvedReference> {
        self.inner.failed_references_from_nodes(ids, kinds)
    }
}

fn overlay<'e>(inner: Vec<Edge>, staged: impl Iterator<Item = &'e Edge>, kinds: &[EdgeKind]) -> Vec<Edge> {
    let mut edges: Vec<Edge> = inner.into_iter().filter(|edge| !is_synthesized_edge(edge)).collect();
    for edge in staged.filter(|edge| kinds.is_empty() || kinds.contains(&edge.kind)) {
        if !edges.iter().any(|kept| same_identity(kept, edge)) {
            edges.push(edge.clone());
        }
    }
    edges
}

fn same_identity(a: &Edge, b: &Edge) -> bool {
    a.source == b.source && a.target == b.target && a.kind == b.kind && a.line == b.line && a.column == b.column
}

/// The store's edge order: kind by its stored text, the far endpoint, line, then column, a missing line or column
/// first as SQLite sorts NULL.
fn by_kind_then(a: &Edge, b: &Edge, a_end: &str, b_end: &str) -> Ordering {
    a.kind
        .as_str()
        .cmp(b.kind.as_str())
        .then_with(|| a_end.cmp(b_end))
        .then(a.line.cmp(&b.line))
        .then(a.column.cmp(&b.column))
}

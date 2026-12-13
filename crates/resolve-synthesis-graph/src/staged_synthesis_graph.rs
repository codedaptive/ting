//! The synthesis stage: the stored graph without its synthesized edges, plus the edges the Go pre-passes staged
//! (fork 4fdda779, db/synthesis-stage.ts:6, :20-41). One file holds the type, its one `impl SynthesisGraph` block and
//! the private helpers that block alone uses.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use crate::synthesis_graph::SynthesisGraph;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

/// A private edge overlay over `inner` (4fdda779, db/synthesis-stage.ts:8-41): edge reads hide every stored edge a
/// synthesis made and add `staged`, so a pass sees what a cold build sees plus the prerequisites staged before it.
pub struct StagedSynthesisGraph<'a> {
    /// The graph the passes read (the store, in a build).
    pub inner: &'a dyn SynthesisGraph,
    /// Prerequisite edges, in the order they were staged.
    pub staged: Vec<Edge>,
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

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.inner.node_by_id(id)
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

/// The view's `edges` (synthesis-stage.ts:30-32): `inner` minus synthesized edges, then each staged edge of the wanted
/// kinds unless one already kept has its identity. The fork's unique index and insert trigger (:26-27, :33-41) ignore
/// a staged edge equal on (source, target, kind, line, column) to a non-synthesized stored edge or an earlier staged
/// one.
fn overlay<'e>(inner: Vec<Edge>, staged: impl Iterator<Item = &'e Edge>, kinds: &[EdgeKind]) -> Vec<Edge> {
    let mut edges: Vec<Edge> = inner.into_iter().filter(|edge| !is_synthesized(edge)).collect();
    for edge in staged.filter(|edge| kinds.is_empty() || kinds.contains(&edge.kind)) {
        if !edges.iter().any(|kept| same_identity(kept, edge)) {
            edges.push(edge.clone());
        }
    }
    edges
}

/// The fork's `SYNTHESIZED_EDGE` (synthesis-stage.ts:6): a top-level `synthesizedBy` that is present and not null;
/// `false` and `0` count. The store's `is_synthesized` applies the same rule to stored metadata text.
fn is_synthesized(edge: &Edge) -> bool {
    edge.metadata
        .as_ref()
        .and_then(|metadata| metadata.get("synthesizedBy"))
        .is_some_and(|by| !by.is_null())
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

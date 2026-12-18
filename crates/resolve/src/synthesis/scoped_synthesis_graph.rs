use std::collections::{BTreeSet, HashSet};

use super::SynthesisGraph;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, UnresolvedReference};

pub(crate) struct ScopedSynthesisGraph<'a> {
    inner: &'a dyn SynthesisGraph,
    ctx: &'a dyn ResolutionContext,
    nodes: Vec<Node>,
}

impl<'a> ScopedSynthesisGraph<'a> {
    pub(crate) fn new(
        inner: &'a dyn SynthesisGraph,
        ctx: &'a dyn ResolutionContext,
        held: &BTreeSet<String>,
    ) -> Self {
        let mut seen = HashSet::new();
        let mut nodes: Vec<_> = held
            .iter()
            .flat_map(|path| ctx.get_nodes_in_file(path))
            .filter(|node| seen.insert(node.id.clone()))
            .collect();
        for index in 0..nodes.len() {
            let id = &nodes[index].id;
            let targets = inner.edges_out(id, &[]).into_iter().map(|edge| edge.target);
            let sources = inner.edges_in(id, &[]).into_iter().map(|edge| edge.source);
            nodes.extend(
                targets
                    .chain(sources)
                    .filter(|id| seen.insert(id.clone()))
                    .filter_map(|id| inner.node_by_id(&id)),
            );
        }
        nodes.sort_unstable_by(|a, b| {
            (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id))
        });
        Self { inner, ctx, nodes }
    }

    pub(crate) fn files(&self) -> Vec<String> {
        let mut files: Vec<_> = self.nodes.iter().map(|node| &node.file_path).collect();
        files.dedup();
        files.into_iter().filter(|path| self.ctx.is_indexed_file(path)).cloned().collect()
    }
}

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

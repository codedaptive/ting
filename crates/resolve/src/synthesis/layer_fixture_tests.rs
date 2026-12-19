use std::collections::BTreeSet;

use super::{layer_synthesis, synth_passes, synthesize_callback_edges, SynthesisGraph};
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

#[derive(Default)]
pub(crate) struct Fixture {
    pub(crate) ctx: MemoryContext,
    pub(crate) edges: Vec<Edge>,
    pub(crate) languages: BTreeSet<Language>,
}

impl Fixture {
    pub(crate) fn connect(&mut self, source: &str, target: &str, kind: EdgeKind) {
        self.edges.push(Edge {
            source: source.into(),
            target: target.into(),
            kind,
            metadata: None,
            line: None,
            column: None,
            provenance: None,
        });
    }
}

impl SynthesisGraph for Fixture {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        let mut nodes: Vec<_> = self.ctx
            .get_all_files()
            .iter()
            .flat_map(|file| self.ctx.get_nodes_in_file(file))
            .filter(|node| node.kind == kind)
            .collect();
        nodes.sort_by(|a, b| {
            (&a.file_path, a.start_line, &a.id).cmp(&(&b.file_path, b.start_line, &b.id))
        });
        nodes
    }

    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.edges
            .iter()
            .filter(|edge| edge.source == id && (kinds.is_empty() || kinds.contains(&edge.kind)))
            .cloned()
            .collect()
    }

    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.edges
            .iter()
            .filter(|edge| edge.target == id && (kinds.is_empty() || kinds.contains(&edge.kind)))
            .cloned()
            .collect()
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.ctx.get_node_by_id(id)
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.ctx.get_nodes_by_name(name)
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.ctx.get_all_files().iter()
            .flat_map(|path| self.ctx.get_nodes_in_file(path))
            .map(|node| node.language)
            .chain(self.languages.iter().copied())
            .collect()
    }
}

pub(crate) fn assert_layer_matches_full(graph: &Fixture, held: &[&str]) {
    let paths = held.iter().map(|path| path.to_string()).collect();
    let full: Vec<_> = synthesize_callback_edges(graph, &graph.ctx, synth_passes())
        .into_iter()
        .filter(|edge| {
            [&edge.source, &edge.target].into_iter().any(|id| {
                graph.node_by_id(id).is_some_and(|node| held.contains(&node.file_path.as_str()))
            })
        })
        .collect();
    assert_eq!(layer_synthesis(graph, &graph.ctx, &paths, &BTreeSet::new()).edges, full, "{held:?}");
}

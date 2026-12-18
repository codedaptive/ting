use std::collections::BTreeSet;

use super::{ScopedSynthesisGraph, SynthesisGraph};
use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::resolve_base::test_support::node;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

#[derive(Default)]
pub(super) struct Fixture {
    pub(super) ctx: MemoryContext,
    edges: Vec<Edge>,
}

impl Fixture {
    pub(super) fn connect(&mut self, source: &str, target: &str, kind: EdgeKind) {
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
        self.ctx
            .get_all_files()
            .iter()
            .flat_map(|file| self.ctx.get_nodes_in_file(file))
            .filter(|node| node.kind == kind)
            .collect()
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
        BTreeSet::from([Language::Typescript])
    }
}

#[test]
fn scope_includes_distinct_direct_neighbours_in_file_order() {
    let mut graph = Fixture::default();
    for (id, path) in [("B", "b.ts"), ("A", "a.ts"), ("C", "c.ts")] {
        graph.ctx.add_file(path, "");
        graph.ctx.add_node(node(id, NodeKind::Class, id, id, path, Language::Typescript, 1));
    }
    graph.connect("A", "B", EdgeKind::Calls);
    graph.edges[0].metadata = Some(serde_json::Map::from_iter([("synthesizedBy".into(), "old".into())]));
    graph.connect("A", "C", EdgeKind::Calls);
    let scoped = ScopedSynthesisGraph::new(&graph, &graph.ctx, &BTreeSet::from(["b.ts".into()]));
    let classes = scoped.nodes_of_kind(NodeKind::Class);
    assert_eq!(classes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    assert_eq!(scoped.files(), ["a.ts", "b.ts"]);
}

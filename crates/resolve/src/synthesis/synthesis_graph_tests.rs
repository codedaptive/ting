// codechi:test zut
use std::cell::Cell;
use std::collections::BTreeSet;

use super::staged_synthesis_graph_tests::{edge, go_graph};
use super::{Fixture, SynthesisGraph};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

#[test]
fn default_edges_into_combines_targets_and_filters_kinds() {
    let mut graph = go_graph();
    graph.edges = vec![
        edge("a", "owner", EdgeKind::Calls, None, None),
        edge("b", "method", EdgeKind::Calls, None, None),
        edge("c", "method", EdgeKind::Contains, None, None),
        edge("d", "other", EdgeKind::Calls, None, None),
    ];
    let edges = graph.edges_into(&["method", "owner"], &[EdgeKind::Calls]);
    let pairs: BTreeSet<_> = edges.iter().map(|e| (e.source.as_str(), e.target.as_str())).collect();
    assert_eq!(pairs, BTreeSet::from([("a", "owner"), ("b", "method")]));
}

#[test]
fn default_nodes_by_ids_skips_missing_nodes() {
    let nodes = go_graph().nodes_by_ids(&["method", "missing", "owner"]);
    let ids: BTreeSet<_> = nodes.iter().map(|n| n.id.as_str()).collect();
    assert_eq!(ids, BTreeSet::from(["method", "owner"]));
}

#[derive(Default)]
pub(super) struct CountingGraph {
    pub(super) fixture: Fixture,
    pub(super) singles: Cell<usize>,
    pub(super) direct_batches: Cell<usize>,
    pub(super) node_batches: Cell<usize>,
}

impl SynthesisGraph for CountingGraph {
    fn edges_in(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.singles.set(self.singles.get() + 1);
        self.fixture.edges_in(id, kinds)
    }

    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.singles.set(self.singles.get() + 1);
        self.fixture.node_by_id(id)
    }

    fn edges_into(&self, ids: &[&str], kinds: &[EdgeKind]) -> Vec<Edge> {
        if kinds == [EdgeKind::Imports, EdgeKind::References, EdgeKind::Calls] {
            self.direct_batches.set(self.direct_batches.get() + 1);
        }
        self.fixture.edges_into(ids, kinds)
    }

    fn nodes_by_ids(&self, ids: &[&str]) -> Vec<Node> {
        self.node_batches.set(self.node_batches.get() + 1);
        assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
        self.fixture.nodes_by_ids(ids)
    }

    fn edges_out(&self, id: &str, kinds: &[EdgeKind]) -> Vec<Edge> {
        self.fixture.edges_out(id, kinds)
    }

    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.fixture.nodes_of_kind(kind)
    }

    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.fixture.nodes_by_name(name)
    }

    fn file_languages(&self) -> BTreeSet<Language> {
        self.fixture.file_languages()
    }
}

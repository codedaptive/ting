//! A graph of the given nodes, for the unit tests that read route nodes.

use std::collections::BTreeSet;

use resolve_synthesis_graph::SynthesisGraph;
use ::resolve_base_model::test_support::node;
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind};

/// Answers `nodes_of_kind` and `nodes_by_name` from its nodes, in their order; no edges.
pub(super) struct RouteGraph(pub(super) Vec<Node>);

impl SynthesisGraph for RouteGraph {
    fn nodes_of_kind(&self, kind: NodeKind) -> Vec<Node> {
        self.0
            .iter()
            .filter(|node| node.kind == kind)
            .cloned()
            .collect()
    }
    fn edges_out(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> {
        Vec::new()
    }
    fn edges_in(&self, _: &str, _: &[EdgeKind]) -> Vec<Edge> {
        Vec::new()
    }
    fn node_by_id(&self, id: &str) -> Option<Node> {
        self.0.iter().find(|node| node.id == id).cloned()
    }
    fn nodes_by_name(&self, name: &str) -> Vec<Node> {
        self.0
            .iter()
            .filter(|node| node.name == name)
            .cloned()
            .collect()
    }
    fn file_languages(&self) -> BTreeSet<Language> {
        self.0.iter().map(|node| node.language).collect()
    }
}

/// A route node `name` with id `id`, in `routes/web.php` at `line`.
pub(super) fn route(id: &str, name: &str, line: u32) -> Node {
    node(
        id,
        NodeKind::Route,
        name,
        name,
        "routes/web.php",
        Language::Php,
        line,
    )
}

use std::collections::BTreeSet;

use super::{Fixture, LayerHeld, LayerReach, ScopedSynthesisGraph, SynthesisGraph};
use ::resolve_base::test_support::node;
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn layer_scope_lists_only_held_and_reached_nodes_in_order() {
    let mut graph = Fixture::default();
    for (id, path) in [("B", "b.ts"), ("A", "a.ts"), ("C", "c.ts")] {
        graph.ctx.add_file(path, "");
        graph.ctx.add_node(node(id, NodeKind::Class, id, id, path, Language::Typescript, 1));
    }
    graph.connect("B", "C", EdgeKind::Calls);
    let held = LayerHeld::new(&graph.ctx, &BTreeSet::from(["b.ts".into()]));
    let reach = LayerReach {
        nodes: ["A", "B", "A"].map(|id| graph.node_by_id(id).unwrap()).into(),
        files: vec![],
    };
    let scoped = ScopedSynthesisGraph::new(&graph, &held, reach);
    let classes = scoped.nodes_of_kind(NodeKind::Class);
    assert_eq!(classes.iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), ["A", "B"]);
    assert_eq!(scoped.edges_out("B", &[])[0].target, "C");
}

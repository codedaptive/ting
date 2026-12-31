// codechi:test zit
use super::neighbour_nodes::neighbour_nodes;
use super::NeighbourSide;
use ::shared::EdgeKind;
use ::shared::NodeKind;
use crate::handlers::test_graph::edge;
use crate::handlers::test_graph::graph_project;
use crate::handlers::test_graph::symbol;

#[test]
fn rit_overloads_deduplicate_both_directions_and_keep_edge_labels() {
    let nodes = [
        symbol("a", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("b", NodeKind::Function, "target", "src/a.rs", 4),
        symbol("c", NodeKind::Function, "caller", "src/c.rs", 2),
    ];
    let edges = [
        edge("c", "a", EdgeKind::Imports),
        edge("c", "b", EdgeKind::Imports),
    ];
    let project = graph_project("neighbour-nodes", &nodes, &edges);
    let opened = project.open();
    let super::NeighbourRows { nodes: hits, labels, .. } =
        neighbour_nodes(&opened, &nodes[..2], NeighbourSide::Callers);
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].id, "c");
    assert_eq!(labels["c"], "import");
    let super::NeighbourRows { nodes: hits, .. } =
        neighbour_nodes(&opened, &nodes[2..], NeighbourSide::Callees);
    assert_eq!(hits.len(), 2);
}

// codechi:test zit
//! `get_ancestors`: the containment chain, nearest first.

use crate::graph::test_support::graph_fixture;
use crate::graph::traversal::GraphTraverser;

#[test]
fn gets_the_ancestors_of_a_node() {
    let g = graph_fixture();
    let ids: Vec<String> = GraphTraverser::new(&g)
        .get_ancestors("method:DerivedClass.print")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, ["class:DerivedClass", "file:derived"]);
}

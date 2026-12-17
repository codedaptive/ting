// codechi:test zit
//! `get_children`: direct `contains` children in edge order.

use crate::graph::test_support::graph_fixture;
use crate::graph::traversal::GraphTraverser;

#[test]
fn gets_the_children_of_a_node() {
    let g = graph_fixture();
    let ids: Vec<String> = GraphTraverser::new(&g)
        .get_children("class:DerivedClass")
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(
        ids,
        [
            "method:DerivedClass.constructor",
            "method:DerivedClass.getName",
            "method:DerivedClass.print",
            "prop:DerivedClass.name"
        ]
    );
    assert!(GraphTraverser::new(&g).get_children("fn:main").is_empty());
}

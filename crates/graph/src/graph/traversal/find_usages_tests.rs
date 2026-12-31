// codechi:test zit
//! `find_usages`: every incoming edge with its source.

use crate::graph::test_support::graph_fixture;
use crate::graph::traversal::GraphTraverser;

#[test]
fn finds_the_usages_of_a_symbol() {
    let g = graph_fixture();
    let usages = GraphTraverser::new(&g).find_usages("class:BaseClass");
    let got: Vec<String> = usages
        .iter()
        .map(|u| format!("{}<{}", u.edge.kind, u.node.id))
        .collect();
    assert_eq!(got, ["contains<file:base", "extends<class:DerivedClass"]);
}

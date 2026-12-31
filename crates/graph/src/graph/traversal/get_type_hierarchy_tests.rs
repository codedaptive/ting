// codechi:test zit
//! `get_type_hierarchy`: graph.test.ts `getTypeHierarchy()`, including #2833 (subtypes, not only ancestors).

use ::shared::EdgeKind;
use crate::graph::test_support::graph_fixture;
use crate::graph::traversal::GraphTraverser;

#[test]
fn returns_the_hierarchy_of_a_class() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).get_type_hierarchy("class:DerivedClass");
    let ids: Vec<&str> = sub.nodes().iter().map(|n| n.id.as_str()).collect();
    assert_eq!(
        ids,
        ["class:DerivedClass", "class:BaseClass", "iface:Printable"]
    );
}

#[test]
fn returns_subtypes_and_implementors_not_only_ancestors_2833() {
    let g = graph_fixture();
    let t = GraphTraverser::new(&g);
    let from_base = t.get_type_hierarchy("class:BaseClass");
    assert!(from_base.contains("class:DerivedClass"));
    assert!(from_base
        .edges
        .iter()
        .any(|e| e.source == "class:DerivedClass"
            && e.target == "class:BaseClass"
            && e.kind == EdgeKind::Extends));
    let from_iface = t.get_type_hierarchy("iface:Printable");
    assert!(from_iface.contains("class:DerivedClass"));
    assert!(from_iface
        .edges
        .iter()
        .any(|e| e.target == "iface:Printable" && e.kind == EdgeKind::Implements));
}

#[test]
fn a_missing_node_is_an_empty_subgraph() {
    let g = graph_fixture();
    let sub = GraphTraverser::new(&g).get_type_hierarchy("non-existent-id");
    assert!(sub.is_empty() && sub.edges.is_empty());
}

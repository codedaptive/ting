// codechi:test zit
//! `get_context`: graph.test.ts `getContext()`.

use crate::graph::queries::GraphQueryManager;
use crate::graph::test_support::graph_fixture;

#[test]
fn returns_the_context_of_a_node() {
    let g = graph_fixture();
    let ctx = GraphQueryManager::new(&g)
        .get_context("class:DerivedClass")
        .unwrap();
    assert_eq!(ctx.focal.id, "class:DerivedClass");
    let ids = |v: &[::shared::Node]| v.iter().map(|n| n.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&ctx.ancestors), ["file:derived"]);
    assert_eq!(ctx.children.len(), 4);
    let inc: Vec<String> = ctx
        .incoming_refs
        .iter()
        .map(|r| format!("{}<{}", r.edge.kind, r.node.id))
        .collect();
    assert_eq!(inc, ["instantiates<fn:main"]);
    let out: Vec<String> = ctx
        .outgoing_refs
        .iter()
        .map(|r| format!("{}>{}", r.edge.kind, r.node.id))
        .collect();
    assert_eq!(
        out,
        ["extends>class:BaseClass", "implements>iface:Printable"]
    );
    assert!(ctx.types.is_empty());
    assert_eq!(ids(&ctx.imports), ["import:derived.base"]);
}

#[test]
fn errs_for_a_missing_node() {
    let g = graph_fixture();
    let err = GraphQueryManager::new(&g)
        .get_context("non-existent-id")
        .unwrap_err();
    assert!(err.contains("Node not found"));
}

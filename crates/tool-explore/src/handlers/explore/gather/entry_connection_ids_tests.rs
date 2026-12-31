// codechi:test rit
use super::super::rendering::explore_render_fixture_tests::{edge, gather, sym};
use super::*;
use ::shared::EdgeKind;
use ::shared::NodeKind;
#[test]
fn type_only_references_are_not_execution_neighbors() {
    let mut g = gather();
    let mut a = sym("A", 1, 2);
    a.kind = NodeKind::Class;
    let mut b = sym("B", 3, 4);
    b.kind = NodeKind::Interface;
    g.subgraph.insert(a);
    g.subgraph.insert(b);
    g.subgraph.insert(sym("run", 5, 6));
    g.named_ids.insert("A".into());
    g.subgraph.edges = vec![
        edge("A", "B", EdgeKind::References),
        edge("A", "run", EdgeKind::Calls),
    ];
    assert_eq!(
        entry_connection_ids(&g),
        std::collections::HashSet::from(["run".into()])
    );
}

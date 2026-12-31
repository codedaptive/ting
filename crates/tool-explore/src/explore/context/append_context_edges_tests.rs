// codechi:test zut
use super::expand_context_tests::edge;
use super::*;
use ::shared::EdgeKind;
#[test]
fn context_keeps_one_relationship_per_triple() {
    let a = edge("a", "b", EdgeKind::Calls);
    let mut b = a.clone();
    b.line = Some(20);
    let mut edges = vec![a];
    append_context_edges(&mut edges, &[b, edge("a", "b", EdgeKind::References)]);
    assert_eq!(edges.len(), 2);
}

// codechi:test rit
use super::engine_test_support::node;
use super::reattach_edges::reattach_edges;

#[test]
fn nothing_incoming_is_nothing_to_do() {
    let (edges, references) = reattach_edges(Vec::new(), &[node("x", "b.rs", "x", 1)], &[]);
    assert!(edges.is_empty() && references.is_empty());
}

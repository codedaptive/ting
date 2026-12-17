// codechi:test rit
//! Tests for cached_nodes.
use super::cached_nodes::cached_nodes;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::run_state::RunState;

#[test]
fn nodes_follow_requested_order_and_omit_unknown_ids() {
    let store = FakeStore { nodes: vec![node("a", "Alpha", "function", "a.rs", 1, 2, "rust"), node("b", "Beta", "class", "b.ts", 3, 4, "typescript")], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let got = cached_nodes(&mut st, &["b".into(), "missing".into(), "a".into(), "b".into()]).unwrap();
    assert_eq!(got.iter().map(|n| (n.id.as_str(), n.language.as_str())).collect::<Vec<_>>(), [("b", "typescript"), ("a", "rust"), ("b", "typescript")]);
}

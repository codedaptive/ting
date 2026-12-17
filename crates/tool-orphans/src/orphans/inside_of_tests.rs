// codechi:test rit
//! Tests for inside_of.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::inside_of::inside_of;
use super::run_state::RunState;
use super::span::Span;

#[test]
fn same_line_sibling_is_outside_but_transitive_ancestor_is_inside() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let mut target = node("t", "target", "function", "a.ts", 1, 1, "typescript");
    target.start_column = 40; target.end_column = 70;
    let sibling = Span { start_line: 1, start_column: 0, end_line: 1, end_column: 30 };
    assert!(!inside_of(&st, &target, "sibling", "a.ts", &sibling));
    st.parents.insert("child".into(), vec!["middle".into()]);
    st.parents.insert("middle".into(), vec!["t".into()]);
    assert!(inside_of(&st, &target, "child", "other.ts", &sibling));
}

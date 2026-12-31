// codechi:test rit
//! Tests for counted_uses.
use super::counted_uses::counted_uses;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::run_state::RunState;

#[test]
fn ignores_self_and_nested_uses_but_counts_outside_use() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let target = node("t", "target", "function", "a.ts", 2, 10, "typescript");
    st.uses.insert("t".into(), vec![edge("t", "t", "a.ts", "a.ts", "calls", 2, 10), edge("inner", "t", "a.ts", "a.ts", "calls", 4, 5), edge("caller", "t", "b.ts", "a.ts", "calls", 4, 5)]);
    assert_eq!(counted_uses(&mut st, &target).iter().map(|e| e.source.as_str()).collect::<Vec<_>>(), ["caller"]);
}

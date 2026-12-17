// codechi:test rit
//! Tests for conforming_types.
use super::conforming_types::conforming_types;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::run_state::RunState;

#[test]
fn containers_are_deduplicated_in_first_seen_order() {
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let member = node("m", "work", "method", "a.ts", 3, 3, "typescript");
    let a = node("a", "A", "class", "a.ts", 1, 4, "typescript");
    let b = node("b", "B", "class", "a.ts", 1, 4, "typescript");
    st.containing.insert("m".into(), vec![a.clone(), b, a]);
    assert_eq!(conforming_types(&mut st, &member).iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["a", "b"]);
}

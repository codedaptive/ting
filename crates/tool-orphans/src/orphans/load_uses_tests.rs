// codechi:test rit
//! Tests for load_uses.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::load_uses::load_uses;
use super::run_state::RunState;

#[test]
fn drops_containment_and_exports_and_loads_use_ancestry() {
    let target = node("t", "run", "function", "a.ts", 1, 2, "typescript");
    let mut store = FakeStore { uses: vec![
        edge("container", "t", "b.ts", "a.ts", "contains", 1, 1),
        edge("exporter", "t", "b.ts", "a.ts", "exports", 1, 1),
        edge("caller", "t", "b.ts", "a.ts", "calls", 2, 2),
    ], ..Default::default() };
    store.parents.insert("caller".into(), vec!["outer".into()]);
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    load_uses(&mut st, &[target]).unwrap();
    assert_eq!(st.uses["t"].iter().map(|u| u.source.as_str()).collect::<Vec<_>>(), ["caller"]);
    assert_eq!(st.parents["caller"], ["outer"]);
    assert!(st.parents["outer"].is_empty());
}

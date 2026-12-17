// codechi:test rit
//! Tests for load_containers.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::load_containers::load_containers;
use super::run_state::RunState;

#[test]
fn keeps_only_type_parents_as_containers() {
    let target = node("m", "run", "method", "a.ts", 2, 2, "typescript");
    let class = node("c", "Widget", "class", "a.ts", 1, 5, "typescript");
    let func = node("f", "outer", "function", "a.ts", 1, 6, "typescript");
    let mut store = FakeStore { nodes: vec![class, func], ..Default::default() };
    store.parents.insert("m".into(), vec!["f".into(), "c".into()]);
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    load_containers(&mut st, &[target]).unwrap();
    assert_eq!(st.parents["m"], ["f", "c"]);
    assert_eq!(st.containing["m"].iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["c"]);
}

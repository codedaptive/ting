// codechi:test rit
//! Tests for with_details.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{blast, node, FakeStore};
use super::run_state::RunState;
use super::with_details::with_details;

#[test]
fn details_default_when_missing_and_cached_nodes_keep_their_values() {
    let mut detailed = node("a", "first", "function", "a.rs", 2, 4, "rust");
    detailed.start_column = 3;
    detailed.end_column = 17;
    let missing = node("b", "second", "function", "b.ts", 7, 9, "typescript");
    let store = FakeStore { nodes: vec![detailed.clone()], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let result = with_details(&mut st, &[blast(&missing), blast(&detailed)]).unwrap();
    assert_eq!(result[0].id, "b");
    assert_eq!((result[0].start_line, result[0].end_line, result[0].start_column, result[0].end_column), (7, 9, 0, u32::MAX));
    assert_eq!(result[0].language, "");
    assert_eq!(result[1], detailed);
    let mut changed = blast(&detailed);
    changed.name = "changed".into();
    assert_eq!(with_details(&mut st, &[changed]).unwrap()[0].name, "first");
}

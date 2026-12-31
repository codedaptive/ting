// codechi:test rit
//! Tests for is_test.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::is_test::is_test;
use super::run_state::RunState;

#[test]
fn marks_paths_names_and_nested_tests_but_not_normal_symbols() {
    let outer = node("outer", "testOuter", "function", "src/a.rs", 1, 5, "rust");
    let store = FakeStore { nodes: vec![outer], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    for (id, name, path, line, expected) in [
        ("path", "helper", "tests/example.rs", 1, true),
        ("name", "testThing", "src/b.rs", 1, true),
        ("inner", "helper", "src/a.rs", 3, true),
        ("normal", "testing", "src/b.rs", 2, false),
    ] {
        assert_eq!(is_test(&mut st, &node(id, name, "function", path, line, line, "rust")).unwrap(), expected, "{id}");
    }
}

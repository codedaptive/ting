// codechi:test rit
//! Tests for used_container.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::run_state::RunState;
use super::used_container::used_container;

#[test]
fn true_only_when_a_containing_type_has_a_counted_use() {
    let used = node("c", "Widget", "class", "a.ts", 1, 10, "typescript");
    let unused = node("u", "Lonely", "class", "a.ts", 12, 15, "typescript");
    let rows = [
        ("no container", vec![], false),
        ("unused container", vec![unused.clone()], false),
        ("used container", vec![used.clone()], true),
        ("used among unused", vec![unused, used], true),
    ];
    let member = node("m", "constructor", "method", "a.ts", 2, 2, "typescript");
    for (label, containers, expected) in rows {
        let store = FakeStore::default();
        let io = FakeIo::default();
        let mut st = RunState::new(&store, &io);
        st.containing.insert("m".into(), containers);
        st.uses.insert("c".into(), vec![edge("caller", "c", "b.ts", "a.ts", "references", 1, 1)]);
        assert_eq!(used_container(&mut st, &member), expected, "{label}");
    }
}

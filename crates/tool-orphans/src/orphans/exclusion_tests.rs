// codechi:test rit
//! Tests for exclusion.
use super::exclusion::exclusion;
use super::exclusion_kind::Exclusion;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::run_state::RunState;
use std::collections::HashMap;

#[test]
fn each_rule_in_order_or_kept_with_external_conformances() {
    let interface = node("i", "Shape", "interface", "a.ts", 1, 5, "typescript");
    let class = node("c", "Widget", "class", "a.ts", 7, 10, "typescript");
    let unused = node("u", "Lonely", "class", "a.ts", 12, 15, "typescript");
    let thing = node("t", "Thing", "struct", "a.rs", 1, 5, "rust");
    let external = HashMap::from([("t".to_string(), vec!["x::Other".to_string()])]);
    let rows = [
        ("test", node("s", "test_helper", "function", "a.rs", 1, 1, "rust"), None, Exclusion::Test),
        ("entry", node("s", "main", "function", "b.rs", 1, 1, "rust"), None, Exclusion::Entry),
        ("implementation", node("s", "area", "method", "a.ts", 2, 2, "typescript"), Some(interface), Exclusion::Implementation),
        ("constructor", node("s", "constructor", "method", "a.ts", 8, 8, "typescript"), Some(class), Exclusion::Constructor),
        ("constructor of an unused type", node("s", "constructor", "method", "a.ts", 13, 13, "typescript"), Some(unused), Exclusion::Kept(None)),
        ("kept", node("s", "orphan", "function", "a.ts", 20, 20, "typescript"), None, Exclusion::Kept(None)),
        ("kept with external", node("s", "work", "method", "a.rs", 2, 2, "rust"), Some(thing), Exclusion::Kept(Some(vec!["Other".to_string()]))),
    ];
    for (label, s, container, expected) in rows {
        let store = FakeStore::default();
        let io = FakeIo::default();
        let mut st = RunState::new(&store, &io);
        st.containing.insert("s".into(), container.into_iter().collect());
        for used in ["i", "c"] {
            st.uses.insert(used.into(), vec![edge("caller", used, "b.ts", "a.ts", "references", 1, 1)]);
        }
        assert_eq!(exclusion(&mut st, &s, &external).unwrap(), expected, "{label}");
    }
}

// codechi:test rit
//! Tests for external_by_type.
use super::external_by_type::external_by_type;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::run_state::RunState;
use std::collections::HashMap;

#[test]
fn reads_only_the_conforming_types_of_methods_and_functions() {
    let external = HashMap::from([
        ("t".to_string(), vec!["std::fmt::Display".to_string()]),
        ("f".to_string(), vec!["x::Run".to_string()]),
        ("n".to_string(), vec!["x::Nested".to_string()]),
        ("o".to_string(), vec!["x::Other".to_string()]),
    ]);
    let thing = node("t", "Thing", "struct", "a.rs", 1, 5, "rust");
    let free = node("f", "Free", "struct", "a.rs", 7, 9, "rust");
    let nested = node("n", "Nested", "struct", "a.rs", 10, 12, "rust");
    let rows: [(&str, Vec<(_, Vec<_>)>, Vec<(&str, Vec<&str>)>); 4] = [
        ("nothing added", vec![], vec![]),
        ("method", vec![(node("m", "fmt", "method", "a.rs", 2, 2, "rust"), vec![thing.clone()])], vec![("t", vec!["std::fmt::Display"])]),
        ("function", vec![(node("g", "run", "function", "a.rs", 8, 8, "rust"), vec![free])], vec![("f", vec!["x::Run"])]),
        ("type is not a member", vec![(node("k", "Inner", "struct", "a.rs", 11, 11, "rust"), vec![nested])], vec![]),
    ];
    for (label, added, expected) in rows {
        let store = FakeStore { external: external.clone(), ..Default::default() };
        let io = FakeIo::default();
        let mut st = RunState::new(&store, &io);
        let mut nodes = Vec::new();
        for (s, containers) in added {
            st.containing.insert(s.id.clone(), containers);
            nodes.push(s);
        }
        let expected: HashMap<String, Vec<String>> = expected
            .into_iter()
            .map(|(id, refs)| (id.to_string(), refs.into_iter().map(str::to_string).collect()))
            .collect();
        assert_eq!(external_by_type(&mut st, &nodes).unwrap(), expected, "{label}");
    }
}

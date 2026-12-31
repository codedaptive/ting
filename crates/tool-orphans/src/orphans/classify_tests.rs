// codechi:test rit
//! Tests for classify.
use super::classify::classify;
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{edge, node, FakeStore};
use super::run_state::RunState;
use crate::report::OrphansReport;
use serde_json::json;

#[test]
fn excludes_tests_nested_tests_and_entries_with_test_precedence() {
    let outer = node("test", "testOuter", "function", "a.rs", 1, 6, "rust");
    let nested = node("nested", "helper", "function", "a.rs", 3, 3, "rust");
    let entry = node("entry", "main", "function", "b.rs", 1, 1, "rust");
    let test_entry = node("both", "main", "function", "tests/a.rs", 1, 1, "rust");
    let store = FakeStore { nodes: vec![outer.clone(), nested.clone()], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let mut report = OrphansReport::default();
    let suspects = classify(&mut st, &[outer, nested, entry, test_entry], &mut report).unwrap();
    assert_eq!(report.excluded.test, 3);
    assert_eq!(report.excluded.entry, 1);
    assert!(suspects.is_empty());
}

#[test]
fn excludes_used_interface_requirement_and_constructor() {
    let interface = node("i", "Shape", "interface", "a.ts", 1, 5, "typescript");
    let requirement = node("r", "area", "method", "a.ts", 2, 2, "typescript");
    let class = node("c", "Widget", "class", "a.ts", 7, 10, "typescript");
    let ctor = node("ctor", "constructor", "method", "a.ts", 8, 8, "typescript");
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    st.containing.insert("r".into(), vec![interface]);
    st.containing.insert("ctor".into(), vec![class]);
    st.uses.insert("i".into(), vec![edge("caller", "i", "b.ts", "a.ts", "references", 1, 1)]);
    st.uses.insert("c".into(), vec![edge("caller", "c", "b.ts", "a.ts", "references", 1, 1)]);
    let mut report = OrphansReport::default();
    assert!(classify(&mut st, &[requirement, ctor], &mut report).unwrap().is_empty());
    assert_eq!(report.excluded.implementation, 1);
    assert_eq!(report.excluded.constructor, 1);
}

#[test]
fn distinguishes_no_use_guessed_and_certain_use() {
    let orphan = node("o", "orphan", "function", "a.ts", 1, 1, "typescript");
    let guessed = node("g", "guessed", "function", "a.ts", 2, 2, "typescript");
    let used = node("u", "used", "function", "a.ts", 3, 3, "typescript");
    let guessed_type = node("gt", "Guessed", "class", "a.ts", 4, 4, "typescript");
    let used_type = node("ut", "Used", "class", "a.ts", 5, 5, "typescript");
    let store = FakeStore::default();
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    let mut guess = edge("caller", "g", "b.ts", "a.ts", "calls", 5, 5);
    guess.metadata = json!({"resolvedBy":"fuzzy", "confidence":0.4}).as_object().cloned();
    st.uses.insert("g".into(), vec![guess]);
    st.uses.insert("u".into(), vec![edge("caller", "u", "b.ts", "a.ts", "references", 6, 6)]);
    for (id, resolver) in [("gt", "fuzzy"), ("ut", "instance-method")] {
        let mut reference = edge("caller", id, "b.ts", "a.ts", "references", 7, 7);
        reference.metadata = json!({"typeQualified":true, "resolvedBy":resolver, "confidence":0.95}).as_object().cloned();
        st.uses.insert(id.into(), vec![reference]);
    }
    let mut report = OrphansReport::default();
    let suspects = classify(&mut st, &[orphan, guessed, used, guessed_type, used_type], &mut report).unwrap();
    assert_eq!(suspects.iter().map(|s| s.entry.id.as_str()).collect::<Vec<_>>(), ["o"]);
    assert_eq!(report.guessed.len(), 2);
    assert_eq!(report.guessed[1].entry.id, "gt");
    assert!(report.guessed[1].edges[0].type_qualified);
    assert_eq!(report.guessed[0].entry.id, "g");
    assert_eq!(report.guessed[0].edge_count, 1);
    assert_eq!(report.guessed[0].edges[0].source, "caller");
}

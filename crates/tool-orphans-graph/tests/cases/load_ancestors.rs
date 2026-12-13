//! Tests for load_ancestors.
use tool_orphans_model::test_support::FakeIo;
use tool_orphans_model::test_support::FakeStore;
use tool_orphans_graph::load_ancestors;
use tool_orphans_graph::RunState;

#[test]
fn loads_transitive_parents_and_terminates_cycles() {
    let mut store = FakeStore::default();
    store.parents.insert("child".into(), vec!["parent".into()]);
    store.parents.insert("parent".into(), vec!["root".into()]);
    store.parents.insert("root".into(), vec!["parent".into()]);
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    load_ancestors(&mut st, &["child".into(), "child".into(), "missing".into()]).unwrap();
    assert_eq!(st.parents["child"], ["parent"]);
    assert_eq!(st.parents["parent"], ["root"]);
    assert_eq!(st.parents["root"], ["parent"]);
    assert!(st.parents["missing"].is_empty());
}

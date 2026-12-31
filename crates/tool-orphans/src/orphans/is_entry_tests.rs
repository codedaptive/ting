// codechi:test rit
//! Tests for is_entry.
use super::fake_orphans_io_tests::FakeIo;
use super::fake_orphans_store_tests::{node, FakeStore};
use super::is_entry::is_entry;
use super::run_state::RunState;

#[test]
fn top_level_main_is_entry_but_nested_main_is_not() {
    let outer = node("outer", "outer", "function", "a.rs", 1, 5, "rust");
    let nested = node("nested", "main", "function", "a.rs", 2, 2, "rust");
    let top = node("top", "main", "function", "b.rs", 1, 1, "rust");
    let store = FakeStore { nodes: vec![outer], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    st.parents.insert("nested".into(), vec!["outer".into()]);
    assert!(is_entry(&mut st, &top).unwrap());
    assert!(!is_entry(&mut st, &nested).unwrap());
}

#[test]
fn swift_main_type_and_its_main_method_are_entries() {
    let app = node("app", "App", "struct", "app.swift", 1, 3, "swift");
    let main = node("main", "main", "method", "app.swift", 2, 2, "swift");
    let other = node("other", "work", "method", "app.swift", 3, 3, "swift");
    let store = FakeStore::default();
    let mut io = FakeIo::default();
    io.sources.insert("app.swift".into(), "@main struct App {\n static func main() {}\n}\n".into());
    let mut st = RunState::new(&store, &io);
    st.containing.insert("main".into(), vec![app.clone()]);
    st.containing.insert("other".into(), vec![app.clone()]);
    assert!(is_entry(&mut st, &app).unwrap());
    assert!(is_entry(&mut st, &main).unwrap());
    assert!(!is_entry(&mut st, &other).unwrap());
}

#[test]
fn runtime_hooks_obey_language_and_scope() {
    let parent = node("parent", "Holder", "class", "a.py", 1, 5, "python");
    let store = FakeStore { nodes: vec![parent], ..Default::default() };
    let io = FakeIo::default();
    let mut st = RunState::new(&store, &io);
    st.parents.insert("nested".into(), vec!["parent".into()]);
    assert!(is_entry(&mut st, &node("go", "init", "function", "a.go", 1, 1, "go")).unwrap());
    assert!(is_entry(&mut st, &node("method", "__len__", "method", "a.py", 1, 1, "python")).unwrap());
    assert!(is_entry(&mut st, &node("hook", "__getattr__", "function", "a.py", 1, 1, "python")).unwrap());
    assert!(!is_entry(&mut st, &node("nested", "__getattr__", "function", "a.py", 2, 2, "python")).unwrap());
    assert!(!is_entry(&mut st, &node("other", "__helper__", "function", "a.py", 3, 3, "python")).unwrap());
}

// codechi:test rit
use super::{indexed_dirty_paths, INDEXED_DIRTY_PATHS_KEY};
use crate::git::{temp_dir, TestDir};
use ::store::Store;

fn store(name: &str) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}

#[test]
fn rit_a_set_written_for_the_stamp_is_read_back() {
    let (_dir, store) = store("dirty-read");
    let state = r#"{"commit":"abc","paths":["a.rs","src/b.rs"]}"#;
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, state, 1).unwrap();
    assert_eq!(indexed_dirty_paths(&store, "abc").unwrap(), Some(vec!["a.rs".into(), "src/b.rs".into()]));
}

#[test]
fn rit_nothing_stored_another_commit_or_a_bad_value_is_not_trusted() {
    let (_dir, store) = store("dirty-untrusted");
    assert_eq!(indexed_dirty_paths(&store, "abc").unwrap(), None);
    for state in [
        "",
        "null",
        r#"{"commit":"other","paths":[]}"#,
        r#"{"commit":"abc"}"#,
        r#"{"commit":"abc","paths":[""]}"#,
        r#"{"commit":"abc","paths":["/etc/passwd"]}"#,
        r#"{"commit":"abc","paths":["a/../../b"]}"#,
        r#"{"commit":"abc","paths":[3]}"#,
    ] {
        store.set_metadata(INDEXED_DIRTY_PATHS_KEY, state, 1).unwrap();
        assert_eq!(indexed_dirty_paths(&store, "abc").unwrap(), None, "{state}");
    }
}

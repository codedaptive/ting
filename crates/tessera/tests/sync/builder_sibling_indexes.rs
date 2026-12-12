// codechi:test rit
//! Tests of `sibling_indexes`: unit cases.

use host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
use repo_state::{git::temp_dir, GitWorktreeEntry, SiblingIndex};
use store::{location::database_path, Store};
use ::builder::seed::sibling_indexes;

#[test]
fn rit_s124_siblings_carry_order_and_commits_and_only_complete_stores_are_indexed() {
    let root = temp_dir("siblings");
    let indexed = root.join("indexed");
    let missing = root.join("missing");
    let foreign = root.join("foreign");
    let rebuilding = root.join("rebuilding");
    let incomplete = root.join("incomplete");
    for path in [&indexed, &missing, &foreign, &rebuilding, &incomplete] {
        std::fs::create_dir(path).unwrap();
    }
    for path in [&indexed, &rebuilding, &incomplete] {
        let store = Store::open_writer(&database_path(path)).unwrap();
        store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
        if path == &incomplete {
            store.begin_index_job(2).unwrap();
        }
    }
    let foreign_db = database_path(&foreign);
    std::fs::create_dir_all(foreign_db.parent().unwrap()).unwrap();
    std::fs::write(foreign_db, b"not a store").unwrap();
    std::fs::write(writer_pid_path(&rebuilding, REBUILD_LOCK_FILE), b"rebuilding").unwrap();
    let entries = vec![
        GitWorktreeEntry { path: indexed.clone(), head: Some("abc".into()) },
        GitWorktreeEntry { path: missing.clone(), head: None },
        GitWorktreeEntry { path: foreign.clone(), head: Some("def".into()) },
        GitWorktreeEntry { path: rebuilding.clone(), head: Some("ghi".into()) },
        GitWorktreeEntry { path: incomplete.clone(), head: Some("jkl".into()) },
    ];
    assert_eq!(sibling_indexes(&entries, &|_| false, None), vec![
        SiblingIndex { worktree: indexed, commit: Some("abc".into()), indexed: true },
        SiblingIndex { worktree: missing, commit: None, indexed: false },
        SiblingIndex { worktree: foreign, commit: Some("def".into()), indexed: false },
        SiblingIndex { worktree: rebuilding, commit: Some("ghi".into()), indexed: false },
        SiblingIndex { worktree: incomplete, commit: Some("jkl".into()), indexed: false },
    ]);
}

#[test]
fn rit_s124_a_complete_store_the_rebuild_closure_holds_is_not_indexed() {
    let root = temp_dir("siblings-held");
    let free = root.join("free");
    let held = root.join("held");
    for path in [&free, &held] {
        std::fs::create_dir(path).unwrap();
        let store = Store::open_writer(&database_path(path)).unwrap();
        store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
    }
    let entries = vec![
        GitWorktreeEntry { path: free.clone(), head: Some("abc".into()) },
        GitWorktreeEntry { path: held.clone(), head: Some("def".into()) },
    ];
    let held_root = held.clone();
    assert_eq!(sibling_indexes(&entries, &|path| path == held_root.as_path(), None), vec![
        SiblingIndex { worktree: free, commit: Some("abc".into()), indexed: true },
        SiblingIndex { worktree: held, commit: Some("def".into()), indexed: false },
    ]);
}

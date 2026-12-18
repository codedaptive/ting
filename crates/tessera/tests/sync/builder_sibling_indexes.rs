// codechi:test rit
//! Tests of `sibling_indexes`: unit cases.

use host_lock::writer::{writer_pid_path, REBUILD_LOCK_FILE};
use repo_state::{git::temp_dir, GitWorktreeEntry, SiblingIndex};
use store::{location::database_path, schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION}, Store};
use crate::support::{git, temp_tree, write};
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
fn zit_other_store_formats_are_not_sibling_sources_and_are_unchanged() {
    let mut failed = Vec::new();
    for (name, version) in [("older", STORE_SCHEMA_VERSION - 1), ("newer", STORE_SCHEMA_VERSION + 1)] {
        let result = std::panic::catch_unwind(|| {
            let tree = temp_tree(&format!("sibling-format-{name}"));
            let root = tree.root.join("sibling");
            std::fs::create_dir(&root).unwrap();
            let db = database_path(&root);
            let store = Store::open_writer(&db).unwrap();
            store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
            store.close().unwrap();
            let connection = rusqlite::Connection::open(&db).unwrap();
            assert_eq!(connection.execute(
                "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
                rusqlite::params![version, STORE_KIT_ID],
            ).unwrap(), 1);
            drop(connection);
            let before = std::fs::read(&db).unwrap();
            let entries = [GitWorktreeEntry { path: root.clone(), head: Some("abc".into()) }];
            assert_eq!(sibling_indexes(&entries, &|_| false, None), vec![
                SiblingIndex { worktree: root, commit: Some("abc".into()), indexed: false },
            ], "{name}");
            let after = std::fs::read(&db).unwrap();
            assert_eq!(after.len(), before.len(), "{name}");
            assert_eq!(after, before, "{name}");
        });
        if result.is_err() { failed.push(name); } else { eprintln!("{name}: PASS"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn zit_locked_request_selects_nearest_indexed_zone_worktree() {
    let tree = temp_tree("locked-request-nearest-zone");
    let main = tree.root.join("main");
    std::fs::create_dir(&main).unwrap();
    git(&main, &["init", "-q"]);
    write(&main, "file.rs", "fn first() {}\n");
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "first"]);
    let store = Store::open_writer(&database_path(&main)).unwrap();
    store.finish_index_job(&Default::default(), &[("fixture", "main")], 1).unwrap();
    store.close().unwrap();
    git(&main, &["worktree", "add", "-q", "--detach", "../zone"]);
    let zone = tree.root.join("zone");
    write(&zone, "file.rs", "fn second() {}\n");
    git(&zone, &["add", "file.rs"]);
    git(&zone, &["commit", "-q", "-m", "second"]);
    let store = Store::open_writer(&database_path(&zone)).unwrap();
    store.finish_index_job(&Default::default(), &[("fixture", "zone")], 1).unwrap();
    store.close().unwrap();
    git(&zone, &["worktree", "add", "-q", "--detach", "../request"]);
    let request = tree.root.join("request");
    git(&zone, &["worktree", "lock", request.to_str().unwrap()]);
    let vcs = repo_state::GitVcs::default();
    let entries = repo_state::list_git_worktrees(&vcs, &request).unwrap();
    let siblings = sibling_indexes(&entries, &|_| false, None);
    let request = std::fs::canonicalize(request).unwrap();
    let zone = std::fs::canonicalize(zone).unwrap();
    let distance = repo_state::GitCommitDistance { vcs: &vcs, dir: request.clone() };
    assert_eq!(repo_state::pick_nearest_indexed_sibling(&request, &siblings, &distance), Some(zone));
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

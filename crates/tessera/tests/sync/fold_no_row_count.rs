// codechi:test rit
//! Catch-up folds on the data directory left by init.

use std::time::Duration;

use ::index::overlay::{sync_base, FOLD_IN_KEY};
use ::index::{build_project_index, indexed_dirty_paths, IndexOptions, INDEXED_AT_COMMIT_KEY};
use ::repo_state::GitVcs;
use ::store::location::DEFAULT_INDEX_DIR;
use ::store::{location::database_path, IndexCompletion, Store};

use crate::support::{git, temp_tree, write, TempTree};

fn built_tree(name: &str, dirty: bool, vcs: &GitVcs) -> (TempTree, Store) {
    let tree = temp_tree(name);
    let root = &tree.root;
    for (path, body) in [
        ("a.rs", "pub fn old_a() {}\n"),
        ("b.rs", "pub fn b() {}\n"),
        ("c.rs", "pub fn c() {}\n"),
        ("d.rs", "pub fn d() {}\n"),
    ] {
        write(root, path, body);
    }
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "initial"]);
    if dirty {
        write(root, "a.rs", "pub fn new_a() {}\n");
    }
    ::store::location::create_directory(root).unwrap();
    let opts = IndexOptions { threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() };
    let db = database_path(root);
    assert!(build_project_index(root, &db, &opts, Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let status = git(root, &["status", "--porcelain", "--untracked-files=all"]);
    assert!(!status.lines().any(|line| line.contains(&format!("{DEFAULT_INDEX_DIR}/"))), "{status}");
    let store = Store::open_writer(&db).unwrap();
    (tree, store)
}

#[test]
fn zit_fold_a_catch_up_after_a_commit_ignores_the_data_folders_gitignore() {
    let vcs = GitVcs::default();
    let (tree, store) = built_tree("fold-data-gitignore", false, &vcs);
    let before = store.write_count().unwrap();
    write(&tree.root, "a.rs", "pub fn new_a() {}\n");
    git(&tree.root, &["add", "a.rs"]);
    git(&tree.root, &["commit", "-q", "-m", "edit"]);
    let opts = IndexOptions { threads: 1, files_per_batch: 1, resolve: false, git: Some(&vcs), ..IndexOptions::default() };
    let result = sync_base(&tree.root, &store, &mut None, &vcs, &opts, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.files_checked, 1, "fold must check only the committed path: {result:?}");
    assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "new_a"));
    assert_eq!(store.write_count().unwrap(), before + 1);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
}

#[test]
fn zit_fold_a_commit_of_rows_already_indexed_keeps_the_write_count() {
    let vcs = GitVcs::default();
    let (tree, store) = built_tree("fold-already-indexed", true, &vcs);
    assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "new_a"));
    let before = store.write_count().unwrap();
    git(&tree.root, &["add", "a.rs"]);
    git(&tree.root, &["commit", "-q", "-m", "commit indexed edit"]);
    let head = git(&tree.root, &["rev-parse", "HEAD"]);
    let opts = IndexOptions { threads: 1, files_per_batch: 1, resolve: false, git: Some(&vcs), ..IndexOptions::default() };
    let result = sync_base(&tree.root, &store, &mut None, &vcs, &opts, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.write_count().unwrap(), before, "a fold changing no row writes no job");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    assert!(store.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
    assert_eq!(indexed_dirty_paths(&store, &head).unwrap(), Some(Vec::new()));
    assert_eq!(result.files_checked, 1, "fold must check only the committed path: {result:?}");
}

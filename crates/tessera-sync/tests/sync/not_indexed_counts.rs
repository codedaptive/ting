//! Whole-tree skip counts across builds, syncs and folds.

use std::path::Path;

use ::index_overlay::fold_in;
use ::index_build::index_repo;
use ::index_engine::{sync_paths, sync_repo};
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::repo_state_git::GitVcs;
use ::store_handle::Store;
use ::watcher::ChangeSet;

use crate::support::{git, temp_tree, write, TempTree};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { threads: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn fixture(name: &str, skips: bool) -> (TempTree, Store, GitVcs) {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    write(&root, "main.rs", "pub fn main_source() {}\n");
    write(&root, "nested/gen.rs", "pub fn generated() {}\n");
    write(&root, "nested/.gitignore", "");
    write(&root, "Makefile", "all:\n");
    write(&root, ".env", "KEY=value\n");
    if skips {
        write(&root, ".gitignore", "build/\n");
        write(&root, "build/generated.rs", "pub fn ignored() {}\n");
        // Ignored by the built-in default pattern alone: no .gitignore line names it.
        write(&root, "node_modules/pkg/index.js", "export const ignored = 1;\n");
        write(&root, "tool.abap", "REPORT tool.\n");
        write(&root, "notes.xyz", "notes\n");
    }
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&tree.root.join("index.db")).unwrap();
    let result = index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    (tree, store, vcs)
}

fn counts(store: &Store, passed_over: &str, passed_over_data: &str, ignored_data: &str) {
    for (key, expected) in [
        ("not_indexed_passed_over", passed_over),
        ("not_indexed_passed_over_data", passed_over_data),
        ("not_indexed_ignored_data", ignored_data),
    ] {
        assert_eq!(store.metadata(key).unwrap().as_deref(), Some(expected), "{key}");
    }
    assert_eq!(store.metadata("not_indexed_ignored_paths").unwrap(), None);
}

fn add_skips(root: &Path) {
    write(root, ".gitignore", "build/\noutput/\n");
    write(root, "output/generated.rs", "pub fn also_ignored() {}\n");
    write(root, "more.abap", "REPORT more.\n");
    write(root, "more.xyz", "more notes\n");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_cold_build_records_skipped_paths", move || {
        let (_tree, store, _vcs) = fixture("counts-cold-skips", true);
        counts(&store, "1", "1", "2");
    });

    cases.check("zit_cold_build_records_zero_skipped_paths", move || {
        let (_tree, store, _vcs) = fixture("counts-cold-zero", false);
        counts(&store, "0", "0", "0");
    });

    cases.check("zit_whole_tree_sync_updates_counts_and_idle_sync_writes_nothing", move || {
        let (tree, store, vcs) = fixture("counts-sync", true);
        let root = tree.root.join("repo");
        add_skips(&root);
        let result = sync_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        counts(&store, "2", "2", "3");
        let revision = store.revision().unwrap();
        let result = sync_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        assert_eq!(store.revision().unwrap(), revision);
        counts(&store, "2", "2", "3");
    });

    cases.check("zit_whole_tree_sync_removes_retired_count", move || {
        let (tree, store, vcs) = fixture("counts-retired", true);
        let root = tree.root.join("repo");
        store.set_metadata("not_indexed_ignored_paths", "7", 1).unwrap();
        write(&root, "main.rs", "pub fn edited_source() {}\n");
        let result = sync_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        counts(&store, "1", "1", "2");
    });

    cases.check("zit_named_path_sync_keeps_last_walk_counts", move || {
        let (tree, store, vcs) = fixture("counts-named", true);
        let root = tree.root.join("repo");
        write(&root, "more.xyz", "more notes\n");
        let changes = ChangeSet { added: vec!["more.xyz".into()], ..ChangeSet::default() };
        let result = sync_paths(&root, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        counts(&store, "1", "1", "2");
    });

    cases.check("zit_fold_reconciles_scope_counts_and_ordinary_fold_keeps_them", move || {
        let (tree, store, vcs) = fixture("counts-fold", true);
        let root = tree.root.join("repo");
        write(&root, "nested/.gitignore", "discard/\n");
        write(&root, "nested/discard/generated.rs", "pub fn ignored_later() {}\n");
        write(&root, "more.xyz", "more notes\n");
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "change scope"]);
        let result = fold_in(&root, &store, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        counts(&store, "1", "2", "3");

        write(&root, "main.rs", "pub fn edited_source() {}\n");
        write(&root, "later.xyz", "later notes\n");
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "ordinary change"]);
        let result = fold_in(&root, &store, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
        assert!(result.success && !result.cancelled, "{result:?}");
        counts(&store, "1", "2", "3");
    });
}

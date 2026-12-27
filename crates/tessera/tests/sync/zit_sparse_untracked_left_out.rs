// codechi:test zit

use std::path::PathBuf;

use ::index::{index_repo, sync_paths, NoSearchSink, ScopeVerdict};
use ::repo_state::{changes_since_index_report, count_pending_changes_report, ChangesSinceIndexOptions, GitVcs, PendingChangeCounts, PendingChangeReport, Vcs};
use ::store::Store;
use ::watcher::ChangeSet;

use crate::support::{git, options, temp_tree, write, TempTree};

fn fixture(name: &str, sparse_before_index: bool) -> (TempTree, PathBuf, Store, GitVcs) {
    let tree = temp_tree(name);
    let root = tree.root.join("repo");
    write(&root, "inside/a.rs", "pub fn inside() {}\n");
    write(&root, "outside/a.rs", "pub fn outside() {}\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "fixture"]);
    if sparse_before_index {
        git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    }
    let vcs = GitVcs::default();
    let store = Store::open_writer(&tree.root.join("plain.db")).unwrap();
    let result = index_repo(&root, &store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    (tree, root, store, vcs)
}

#[test]
fn zit_an_untracked_file_under_a_left_out_folder_is_not_synced() {
    let (_tree, root, store, vcs) = fixture("sparse-untracked-sync", true);
    write(&root, "outside/local.rs", "pub fn local() {}\n");
    let changes = ChangeSet { changed: vec!["outside/local.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&root, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.file_by_path("outside/local.rs").unwrap().is_some(), false);
}

#[test]
fn zit_an_untracked_file_under_a_left_out_folder_is_out_of_path_scope() {
    let (_tree, root, _store, _vcs) = fixture("sparse-untracked-scope", true);
    write(&root, "outside/local.rs", "pub fn local() {}\n");
    assert_eq!(
        ::index::project_index::path_scope_in(&root, &["outside/local.rs".into()], None),
        [ScopeVerdict::LeftOut]
    );
}

#[test]
fn zit_an_untracked_file_under_a_left_out_folder_is_not_pending() {
    let (_tree, root, store, _vcs) = fixture("sparse-untracked-pending", true);
    write(&root, "outside/local.rs", "pub fn local() {}\n");
    let reader = Store::open_reader(store.path()).unwrap();
    let scan = ChangesSinceIndexOptions::default().scan;
    assert_eq!(
        count_pending_changes_report(&root, &reader, &scan, None).unwrap(),
        PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 0, removed: 0 }, sparse_unread: false }
    );
}

#[test]
fn zit_an_untracked_file_under_a_left_out_folder_is_not_measured() {
    let (_tree, root, store, _vcs) = fixture("sparse-untracked-measured", true);
    write(&root, "outside/local.rs", "pub fn local() {}\n");
    let reader = Store::open_reader(store.path()).unwrap();
    assert_eq!(
        changes_since_index_report(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap(),
        Some(PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 0, removed: 0 }, sparse_unread: false })
    );
}

#[test]
fn zit_a_tracked_left_out_file_in_a_one_layer_folder_leaves_the_index() {
    let (_tree, root, store, vcs) = fixture("sparse-one-layer-remove", false);
    assert_eq!(store.file_by_path("outside/a.rs").unwrap().is_some(), true);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    let changes = ChangeSet { changed: vec!["outside/a.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&root, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.file_by_path("outside/a.rs").unwrap().is_some(), false);
}

#[test]
fn zit_a_leftover_sparse_file_in_a_folder_that_is_not_sparse_drops_nothing() {
    let (_tree, root, store, vcs) = fixture("sparse-leftover-patterns", false);
    let before = store.file_by_path("outside/a.rs").unwrap().unwrap();
    write(&root, ".git/info/sparse-checkout", "/*\n!/*/\n/inside/\n");
    assert_eq!(vcs.is_sparse(&root).unwrap(), false);
    write(&root, "outside/a.rs", "pub fn changed_outside() {}\n");

    let reader = Store::open_reader(store.path()).unwrap();
    let pending = count_pending_changes_report(&root, &reader, &ChangesSinceIndexOptions::default().scan, None).unwrap();
    let scope = ::index::project_index::path_scope_in(&root, &["outside/a.rs".into()], None);
    let changes = ChangeSet { changed: vec!["outside/a.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&root, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let updated = store.file_by_path("outside/a.rs").unwrap().is_some_and(|file| file.content_hash != before.content_hash);
    assert_eq!(
        (pending, scope, updated),
        (PendingChangeReport { counts: PendingChangeCounts { added: 0, modified: 1, removed: 0 }, sparse_unread: false }, vec![ScopeVerdict::InScope], true)
    );
}

#[test]
fn zit_an_unreadable_sparse_set_leaves_the_index_as_it_is() {
    let (_tree, root, store, vcs) = fixture("sparse-unreadable-patterns", false);
    git(&root, &["sparse-checkout", "set", "--cone", "inside"]);
    let before = [store.file_by_path("inside/a.rs").unwrap(), store.file_by_path("outside/a.rs").unwrap()];
    assert!(before.iter().all(Option::is_some));
    let patterns = root.join(".git/info/sparse-checkout");
    std::fs::remove_file(&patterns).unwrap();
    std::fs::create_dir(&patterns).unwrap();
    assert_eq!(vcs.is_sparse(&root).unwrap(), true);
    assert!(vcs.sparse_leaves_out(&root, "inside/a.rs").is_err());
    assert!(vcs.sparse_leaves_out(&root, "outside/b.rs").is_err());
    write(&root, "inside/a.rs", "pub fn changed_inside() {}\n");
    write(&root, "outside/b.rs", "pub fn new_outside() {}\n");

    let reader = Store::open_reader(store.path()).unwrap();
    let pending = count_pending_changes_report(&root, &reader, &ChangesSinceIndexOptions::default().scan, None).unwrap();
    assert!(pending.sparse_unread);
    let measured = changes_since_index_report(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap();
    assert!(measured.unwrap().sparse_unread);
    assert_eq!(::repo_state::changes_since_index(&root, &reader, &ChangesSinceIndexOptions::default()).unwrap(), None);
    assert_eq!(
        ::index::project_index::path_scope_in(&root, &["inside/a.rs".into()], None),
        [ScopeVerdict::SparseUnread]
    );
    let changes = ChangeSet { changed: vec!["inside/a.rs".into(), "outside/b.rs".into()], ..ChangeSet::default() };
    let result = sync_paths(&root, &store, &changes, &options(&vcs), None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    let after = [store.file_by_path("inside/a.rs").unwrap(), store.file_by_path("outside/a.rs").unwrap()];
    assert_eq!(
        (after, store.file_by_path("outside/b.rs").unwrap().is_some(), pending.counts),
        (before, false, PendingChangeCounts { added: 0, modified: 0, removed: 0 })
    );
}

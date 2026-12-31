// codechi:test rit
//! Overlay construction and fold-in over real git repositories and stores.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use ::index::overlay::{build_overlay, catch_up_overlay, finish_overlay, fold_in, FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use ::index::{index_repo, indexed_dirty_paths, sync_paths, IndexOptions, IndexPhase, IndexProgress, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{GitVcs, Revision};
use ::resolve::synthesis::SYNTHESIS_PENDING_KEY;
use ::store::{LayeredStore, Store, StoreError};
use ::watcher::ChangeSet;

use crate::support::{git, snapshot, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, git: Some(vcs), ..IndexOptions::default() }
}

fn repository(root: &Path) {
    write(root, "edit.rs", "pub fn edit() {}\n");
    write(root, "delete.rs", "pub fn delete() {}\n");
    write(root, "dirty.rs", "pub fn dirty() {}\n");
    write(root, "keep.rs", "pub fn keep() {}\n");
    git(root, &["init", "-q"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "base"]);
}

fn build(root: &Path, db: &Path, vcs: &GitVcs) -> Store {
    let store = Store::open_writer(db).unwrap();
    let result = index_repo(root, &store, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    store
}

fn land(root: &Path) -> String {
    write(root, "edit.rs", "pub fn edited() {}\n");
    write(root, "add.rs", "pub fn added() {}\n");
    std::fs::remove_file(root.join("delete.rs")).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "land"]);
    git(root, &["rev-parse", "HEAD"])
}

#[test]
fn zit_overlay_build_writes_only_the_changed_files() {
    let tree = temp_tree("overlay-build");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let commit = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(commit.clone()));
    let before = snapshot(&base);
    let revision = base.content_revision().unwrap();
    let keep = base.file_by_path("keep.rs").unwrap();
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    land(&worktree);
    write(&worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
    let layer = LayeredStore::create(&tree.root.join("overlay.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
    let base_commit = Revision(commit);
    let (handle, result) = build_overlay(layer, revision, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.added, ["add.rs"]);
    assert_eq!(result.modified, ["dirty.rs", "edit.rs"]);
    assert_eq!(result.removed, ["delete.rs"]);
    assert!(handle.file_by_path("add.rs").unwrap().is_some());
    assert!(handle.file_by_path("delete.rs").unwrap().is_none());
    assert_eq!(handle.file_by_path("keep.rs").unwrap(), keep);
    assert_ne!(base.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"), "the resolved base owes no synthesis");
    assert_eq!(handle.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("0"), "a resolving sync on an overlay runs the synthesis it owes");
    assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
    let overlay_revision = handle.revision().unwrap();
    assert!(finish_overlay(&handle, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap().is_none());
    assert_eq!(handle.revision().unwrap(), overlay_revision);
    assert_eq!(snapshot(&base), before);
    assert_eq!(base.content_revision().unwrap(), revision);
}

#[test]
fn zit_layer_build_writes_only_the_differing_files_in_one_batch() {
    let tree = temp_tree("layer-one-batch");
    let root = tree.root.join("base");
    repository(&root);
    for n in 0..8 {
        write(&root, &format!("unchanged{n}.rs"), &format!("pub fn unchanged{n}() {{}}\n"));
    }
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "more base files"]);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let before = snapshot(&base);
    let keep = base.file_by_path("unchanged0.rs").unwrap();
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    land(&worktree);
    write(&worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
    let opts = IndexOptions { indexed_at: Some(1_000), threads: 1, git: Some(&vcs), ..IndexOptions::default() };
    let mut stores = 0;
    let (handle, result) = catch_up_overlay(
        &tree.root.join("overlay.db"), &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())), &vcs, &worktree,
        &opts, &mut |p| { if matches!(p.phase, IndexPhase::Storing) { stores += 1; } }, None,
    ).unwrap();
    let result = result.unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.added, ["add.rs"]);
    assert_eq!(result.modified, ["dirty.rs", "edit.rs"]);
    assert_eq!(result.removed, ["delete.rs"]);
    assert_eq!(result.files_checked, 4);
    assert!(keep.is_some());
    assert_eq!(handle.file_by_path("unchanged0.rs").unwrap(), keep);
    assert_eq!(snapshot(&base), before);
    assert_eq!(stores, 1);
}

#[test]
fn zit_layer_sync_batches_removals_and_changes_once_each() {
    let tree = temp_tree("layer-sync-batches");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let before = snapshot(&base);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    write(&worktree, "delete.rs", "pub fn temporary() {}\n");
    write(&worktree, "dirty.rs", "pub fn temporary_dirty() {}\n");
    let opts = IndexOptions {
        resolve: false,
        files_per_batch: ::index::COLD_BUILD_FILES_PER_BATCH,
        git: None,
        ..options(&vcs)
    };
    let (layer, result) = catch_up_overlay(
        &tree.root.join("overlay.db"), &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())), &vcs, &worktree,
        &opts, &mut |_| {}, None,
    ).unwrap();
    assert!(result.unwrap().success);
    let revision = layer.content_revision().unwrap();
    assert_ne!(revision, 0);
    std::fs::remove_file(worktree.join("delete.rs")).unwrap();
    std::fs::remove_file(worktree.join("dirty.rs")).unwrap();
    write(&worktree, "edit.rs", "pub fn edited() {}\n");
    write(&worktree, "keep.rs", "pub fn kept_changed() {}\n");
    let changes = ChangeSet {
        changed: vec!["edit.rs".into(), "keep.rs".into()],
        removed: vec!["delete.rs".into(), "dirty.rs".into()],
        ..ChangeSet::default()
    };
    let result = sync_paths(&worktree, &layer, &changes, &opts, None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.removed, ["delete.rs", "dirty.rs"]);
    assert_eq!(result.modified, ["edit.rs", "keep.rs"]);
    assert_eq!(layer.content_revision().unwrap() - revision, 2);
    assert_eq!(snapshot(&base), before);
}

#[test]
fn zit_layer_does_not_owe_synthesis_the_base_left_pending() {
    let tree = temp_tree("layer-base-pending");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    base.set_metadata(SYNTHESIS_PENDING_KEY, "1", 1_001).unwrap();
    let before = snapshot(&base);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    write(&worktree, "edit.rs", "pub fn edit() { let x = 1; }\n");
    let opts = IndexOptions { resolve: false, ..options(&vcs) };
    let (handle, result) = catch_up_overlay(
        &tree.root.join("overlay.db"), &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())), &vcs, &worktree,
        &opts, &mut |_| {}, None,
    ).unwrap();
    let result = result.unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["edit.rs"]);
    assert_eq!(base.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("1"));
    assert_eq!(snapshot(&base), before);
    assert_eq!(handle.metadata(SYNTHESIS_PENDING_KEY).unwrap().as_deref(), Some("0"));
}

#[test]
fn zit_overlay_build_stopped_partway_is_finished_by_finish_overlay() {
    let tree = temp_tree("overlay-build-interrupted");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let base_commit = Revision(git(&root, &["rev-parse", "HEAD"]));
    let before = snapshot(&base);
    let revision = base.content_revision().unwrap();
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    land(&worktree);
    write(&worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
    let layer = LayeredStore::create(&tree.root.join("interrupted.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
    let cancel = AtomicBool::new(false);
    let mut progress = |p: &IndexProgress| {
        if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let (handle, result) = build_overlay(layer, revision, &vcs, &worktree, &base_commit, &options(&vcs), &mut progress, Some(&cancel)).unwrap();
    assert!(cancel.load(Ordering::SeqCst), "the first file was not written");
    assert!(result.cancelled, "{result:?}");
    assert_eq!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
    let result = finish_overlay(&handle, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap().unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
    let fresh = LayeredStore::create(&tree.root.join("fresh.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
    let (fresh, result) = build_overlay(fresh, revision, &vcs, &worktree, &base_commit, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(snapshot(&handle), snapshot(&fresh));
    assert_eq!(snapshot(&base), before);
}

#[test]
fn zit_overlay_restat_keeps_base_content() {
    let tree = temp_tree("overlay-restat");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let before = base.file_by_path("keep.rs").unwrap().unwrap();
    let nodes = base.nodes_by_file("keep.rs").unwrap();
    assert!(!nodes.is_empty());
    let snapshot_before = snapshot(&base);
    let revision = base.content_revision().unwrap();
    let handle = LayeredStore::create(&tree.root.join("overlay.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap().into_store();
    let modified_at = 1_500_000_000_000;
    assert_ne!(before.modified_at, modified_at);
    std::fs::File::options().write(true).open(root.join("keep.rs")).unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1_500_000_000)).unwrap();
    let changes = ChangeSet { changed: vec!["keep.rs".into()], ..ChangeSet::default() };
    let opts = IndexOptions { resolve: false, git: None, ..options(&vcs) };
    let result = sync_paths(&root, &handle, &changes, &opts, None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(), "{result:?}");
    assert_eq!(handle.file_by_path("keep.rs").unwrap().unwrap(), ::shared::FileRecord { modified_at, ..before });
    assert_eq!(handle.nodes_by_file("keep.rs").unwrap(), nodes);
    assert_eq!(snapshot(&base), snapshot_before);
    assert_eq!(base.content_revision().unwrap(), revision);
}

#[test]
fn zit_fold_in_updates_only_the_landed_files() {
    let tree = temp_tree("fold-in");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let unchanged: Vec<_> = ["dirty.rs", "keep.rs"].iter().map(|path| {
        (path, base.file_by_path(path).unwrap(), base.nodes_by_file(path).unwrap())
    }).collect();
    let head = land(&root);
    let result = fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.added, ["add.rs"]);
    assert_eq!(result.modified, ["edit.rs"]);
    assert_eq!(result.removed, ["delete.rs"]);
    for (path, record, nodes) in unchanged {
        assert_eq!(base.file_by_path(path).unwrap(), record);
        assert_eq!(base.nodes_by_file(path).unwrap(), nodes);
    }
    let cold = build(&root, &tree.root.join("cold.db"), &vcs);
    assert_eq!(snapshot(&base), snapshot(&cold));
    assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    assert_eq!(indexed_dirty_paths(&base, &head).unwrap(), Some(vec![]));
    assert!(base.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
    assert!(fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().is_none());
}

#[test]
fn zit_fold_interrupted_after_its_first_row_keeps_its_last_revision_under_its_marks_and_folds_again() {
    let tree = temp_tree("fold-interrupted");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let base = build(&root, &tree.root.join("base.db"), &vcs);
    let layer = LayeredStore::create(&tree.root.join("overlay.db"), Box::new(Store::open_reader(base.path()).unwrap())).unwrap().into_store();
    assert!(layer.file_by_path("keep.rs").unwrap().is_some(), "the layer answers while the base is where it was pinned");
    let built = git(&root, &["rev-parse", "HEAD"]);
    let head = land(&root);
    let cancel = AtomicBool::new(false);
    let mut progress = |p: &IndexProgress| {
        if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let result = fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut progress, Some(&cancel)).unwrap();
    assert!(cancel.load(Ordering::SeqCst), "the first file was not written");
    assert!(result.is_some_and(|r| r.cancelled));
    assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(built), "the last finished revision, kept mid-fold");
    assert_eq!(base.completion().unwrap(), ::store::IndexCompletion::Incomplete);
    assert!(!base.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
    let answer = catch_up_overlay(&tree.root.join("during-fold.db"), &|| Ok(Box::new(Store::open_reader(base.path()).unwrap())),
        &vcs, &root, &options(&vcs), &mut |_| {}, None);
    assert!(answer.is_ok(), "catch-up must not wait for the base fold");
    let (during_fold, result) = answer.unwrap();
    assert!(result.is_some_and(|result| result.success));
    assert_eq!(during_fold.completion().unwrap(), ::store::IndexCompletion::Incomplete);
    assert!(matches!(layer.file_by_path("keep.rs"), Err(StoreError::StaleLayer { .. })));
    let completed = fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
    assert!(completed.success && !completed.cancelled, "{completed:?}");
    assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    let cold = build(&root, &tree.root.join("cold.db"), &vcs);
    assert_eq!(snapshot(&base), snapshot(&cold));
}

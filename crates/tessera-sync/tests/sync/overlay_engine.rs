//! Overlay construction and fold-in over real git repositories and stores.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, UNIX_EPOCH};

use ::index_overlay::{build_overlay, finish_overlay, fold_in, FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use ::index_build::index_repo;
use ::index_git::indexed_dirty_paths;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::index_engine::sync_paths;
use ::index_types::IndexOptions;
use index_data::{IndexPhase, IndexProgress};
use ::index_search::NoSearchSink;
use ccvcslib::{GitVcs, Revision};
use ::resolve_synthesis_graph::SYNTHESIS_PENDING_KEY;
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use ::store_kit::StoreError;
use ::watcher_bursts::ChangeSet;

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
    assert_eq!(base.completion().unwrap(), ::graph_data::IndexCompletion::Incomplete);
    assert!(!base.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
    assert!(matches!(::index_overlay::base_claim(&base), Err(::index_overlay::OverlayError::BaseMoving)));
    assert!(matches!(layer.file_by_path("keep.rs"), Err(StoreError::StaleLayer { .. })));
    let completed = fold_in(&root, &base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
    assert!(completed.success && !completed.cancelled, "{completed:?}");
    assert_eq!(base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    let cold = build(&root, &tree.root.join("cold.db"), &vcs);
    assert_eq!(snapshot(&base), snapshot(&cold));
}

mod changes;

pub(crate) fn cases(cases: &mut crate::Cases) {
    changes::cases(cases);
}

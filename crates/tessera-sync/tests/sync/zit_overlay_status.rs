//! Status over a read-only overlay compared with a cold index of the same worktree.

use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use ::index_overlay::build_overlay;
use ::index_build::index_repo;
use ::index_status::{read_index_build_facts, read_index_status_facts, IndexState};
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use repo_state_freshness::{count_changes_since_index, ChangesSinceIndexOptions};
use repo_state_freshness::PendingChangeCounts;
use ccvcslib::{GitVcs, Revision};
use ::store_overlay::LayeredStore;
use ::store_handle::Store;

use crate::support::{git, temp_tree, write};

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

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_overlay_status_equals_a_full_index", move || {
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let tree = temp_tree("overlay-status");
            let root = tree.root.join("base");
            repository(&root);
            let vcs = GitVcs::default();
            let base = build(&root, &tree.root.join("base.db"), &vcs);
            let commit = Revision(git(&root, &["rev-parse", "HEAD"]));
            let revision = base.content_revision().unwrap();
            let worktree = tree.root.join("worktree");
            git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
            land(&worktree);
            write(&worktree, "dirty.rs", "pub fn dirty_changed() {}\n");

            let overlay = tree.root.join("overlay.db");
            let layer = LayeredStore::create(&overlay, Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
            let (handle, result) = build_overlay(layer, revision, &vcs, &worktree, &commit, &options(&vcs), &mut |_| {}, None).unwrap();
            assert!(result.success, "{result:?}");
            drop(handle);
            let cold = build(&worktree, &tree.root.join("cold.db"), &vcs);
            let reader = LayeredStore::open_reader(&overlay, Box::new(Store::open_reader(base.path()).unwrap())).unwrap();

            // Edge and reference counts are not compared: the status facts hold none.
            assert_eq!(read_index_status_facts(&reader, &worktree).unwrap(), read_index_status_facts(&cold, &worktree).unwrap());
            let build_facts = read_index_build_facts(&reader).unwrap();
            assert_eq!(build_facts, read_index_build_facts(&cold).unwrap());
            assert_eq!(build_facts.state, Some(IndexState::Complete));
            let scan = ChangesSinceIndexOptions::default().scan;
            let changes = count_changes_since_index(&source_files::DiskSource, &worktree, &reader, &scan).unwrap();
            assert_eq!(changes, count_changes_since_index(&source_files::DiskSource, &worktree, &cold, &scan).unwrap());
            assert_eq!(changes, PendingChangeCounts::default());
            send.send(()).unwrap();
        });
        receive.recv_timeout(Duration::from_secs(120)).expect("overlay status test failed or hung");
    });
}

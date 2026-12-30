// codechi:test zit

use ::index::overlay::sync_current_overlay;
use ::repo_state::GitVcs;

use crate::support::{git, options, write, Fixture};

#[test]
fn zit_left_out_reverted_path_falls_back_to_base() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-held-reverted", &vcs);
    write(&f.folder, "outside/b.rs", "pub fn changed() {}\n");
    let layer = f.catch_up(&vcs);
    assert!(layer.held_paths().unwrap().contains("outside/b.rs"));

    git(&f.folder, &["checkout", "--", "outside/b.rs"]);
    git(&f.folder, &["sparse-checkout", "set", "--cone", "inside"]);
    assert!(!f.folder.join("outside/b.rs").exists());
    assert!(sync_current_overlay(&layer, &vcs, &f.folder, None, &options(&vcs), None).unwrap().success);
    assert!(!layer.held_paths().unwrap().contains("outside/b.rs"));
    assert_eq!(
        layer.file_by_path("outside/b.rs").unwrap().unwrap().content_hash,
        f.base.file_by_path("outside/b.rs").unwrap().unwrap().content_hash
    );
}

#[test]
fn zit_left_out_path_deleted_in_head_is_tombstoned() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-held-head-deleted", &vcs);
    git(&f.folder, &["sparse-checkout", "set", "--cone", "inside"]);
    let layer = f.catch_up(&vcs);
    git(&f.folder, &["rm", "-q", "--sparse", "outside/b.rs"]);
    git(&f.folder, &["commit", "-q", "-m", "delete outside"]);
    assert!(sync_current_overlay(&layer, &vcs, &f.folder, None, &options(&vcs), None).unwrap().success);
    assert!(f.base.file_by_path("outside/b.rs").unwrap().is_some());
    assert!(layer.file_by_path("outside/b.rs").unwrap().is_none());
    assert!(layer.held_paths().unwrap().contains("outside/b.rs"));
}

#[test]
fn zit_deleted_untracked_held_path_leaves_sparse_layer() {
    let vcs = GitVcs::default();
    let f = Fixture::new("sparse-held-untracked-deleted", &vcs);
    git(&f.folder, &["sparse-checkout", "set", "--cone", "inside"]);
    write(&f.folder, "inside/new.rs", "pub fn new_file() {}\n");
    let layer = f.catch_up(&vcs);
    assert!(layer.held_paths().unwrap().contains("inside/new.rs"));

    std::fs::remove_file(f.folder.join("inside/new.rs")).unwrap();
    assert!(sync_current_overlay(&layer, &vcs, &f.folder, None, &options(&vcs), None).unwrap().success);
    assert!(layer.file_by_path("inside/new.rs").unwrap().is_none());
}

#[test]
fn zit_deleted_untracked_held_path_leaves_whole_tree_layer() {
    let vcs = GitVcs::default();
    let f = Fixture::new("whole-held-untracked-deleted", &vcs);
    write(&f.folder, "inside/new.rs", "pub fn new_file() {}\n");
    let layer = f.catch_up(&vcs);
    assert!(layer.held_paths().unwrap().contains("inside/new.rs"));

    std::fs::remove_file(f.folder.join("inside/new.rs")).unwrap();
    assert!(sync_current_overlay(&layer, &vcs, &f.folder, None, &options(&vcs), None).unwrap().success);
    assert!(layer.file_by_path("inside/new.rs").unwrap().is_none());
}

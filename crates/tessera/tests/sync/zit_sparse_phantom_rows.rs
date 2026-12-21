// codechi:test zit

use ::index::overlay::sync_current_overlay;
use ::index::{index_repo, NoSearchSink};
use ::repo_state::GitVcs;
use ::store::Store;

use crate::support::{git, options, temp_tree, write, Fixture};

fn fixture(name: &str, vcs: &GitVcs) -> Fixture {
    let tree = temp_tree(name);
    let root = tree.root.join("base");
    write(&root, "inside/old.rs", "pub fn old() {}\n");
    write(&root, "outside/x.rs", "pub fn base() {}\n");
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
    assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let folder = tree.root.join("folder");
    git(&tree.root, &["clone", "-q", root.to_str().unwrap(), folder.to_str().unwrap()]);
    Fixture { tree, folder, base }
}

fn sync(f: &Fixture, vcs: &GitVcs, handle: &Store) {
    assert!(sync_current_overlay(handle, vcs, &f.folder, None, &options(vcs), None).unwrap().success);
}

#[test]
fn zit_a_reverted_rename_in_a_sparse_overlay_leaves_no_row_for_the_missing_path() {
    let vcs = GitVcs::default();
    for (name, sparse) in [("whole", false), ("sparse", true)] {
        let f = fixture(name, &vcs);
        if sparse {
            git(&f.folder, &["sparse-checkout", "set", "--cone", "inside"]);
        }
        let handle = f.catch_up(&vcs);
        std::fs::rename(f.folder.join("inside/old.rs"), f.folder.join("inside/new.rs")).unwrap();
        sync(&f, &vcs, &handle);
        assert!(handle.file_by_path("inside/new.rs").unwrap().is_some(), "{name}: renamed path must be indexed");
        git(&f.folder, &["restore", "--", "inside/old.rs"]);
        std::fs::remove_file(f.folder.join("inside/new.rs")).unwrap();
        sync(&f, &vcs, &handle);
        assert!(handle.file_by_path("inside/new.rs").unwrap().is_none(), "{name}: reverted rename must not leave a missing path in the view");
        assert!(handle.file_by_path("inside/old.rs").unwrap().is_some(), "{name}: original path must answer");
    }
}

#[test]
fn zit_a_committed_path_left_out_of_a_sparse_overlay_answers_with_the_base_record() {
    let vcs = GitVcs::default();
    let f = fixture("sparse-left-out-base-record", &vcs);
    let base_hash = f.base.file_by_path("outside/x.rs").unwrap().unwrap().content_hash;
    let handle = f.catch_up(&vcs);
    write(&f.folder, "outside/x.rs", "pub fn changed_in_layer() {}\n");
    git(&f.folder, &["add", "outside/x.rs"]);
    git(&f.folder, &["commit", "-q", "-m", "layer change"]);
    sync(&f, &vcs, &handle);
    assert!(handle.held_paths().unwrap().contains("outside/x.rs"));
    assert_ne!(handle.file_by_path("outside/x.rs").unwrap().unwrap().content_hash, base_hash);
    git(&f.folder, &["sparse-checkout", "set", "--cone", "inside"]);
    assert!(!f.folder.join("outside/x.rs").exists());
    sync(&f, &vcs, &handle);
    assert_eq!(handle.file_by_path("outside/x.rs").unwrap().unwrap().content_hash, base_hash, "left-out path must answer from the base");
    assert!(!handle.held_paths().unwrap().contains("outside/x.rs"), "left-out path must not be held or hidden by the layer");
}

#[test]
fn zit_a_held_path_still_on_disk_in_a_sparse_overlay_is_kept() {
    let vcs = GitVcs::default();
    let f = fixture("sparse-held-on-disk", &vcs);
    git(&f.folder, &["sparse-checkout", "set", "--cone", "inside"]);
    let handle = f.catch_up(&vcs);
    write(&f.folder, "inside/old.rs", "pub fn changed_in_layer() {}\n");
    sync(&f, &vcs, &handle);
    assert!(handle.held_paths().unwrap().contains("inside/old.rs"));
    let layer_hash = handle.file_by_path("inside/old.rs").unwrap().unwrap().content_hash;
    assert_ne!(layer_hash, f.base.file_by_path("inside/old.rs").unwrap().unwrap().content_hash);
    sync(&f, &vcs, &handle);
    assert!(f.folder.join("inside/old.rs").is_file());
    assert_eq!(handle.file_by_path("inside/old.rs").unwrap().unwrap().content_hash, layer_hash, "held path must keep its layer content");
}

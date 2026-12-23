// codechi:test zit
use ::index::overlay::{catch_up_overlay, sync_current_overlay};
use ::index::{index_repo, NoSearchSink};
use ::repo_state::GitVcs;
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::Store;
use crate::support::{git, options, temp_tree, write};

#[test]
fn zit_base_move_drops_a_layer_held_row_whose_file_is_absent_and_named_by_no_diff() {
    let tree = temp_tree("layer-held-absent");
    let root = tree.root.join("base");
    write(&root, "gone.rs", "pub fn gone() {}\n");
    write(&root, "keep.rs", "pub fn keep() {}\n");
    git(&root, &["init", "-q"]);
    write(&root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let opts = options(&vcs);
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    write(&worktree, "gone.rs", "pub fn gone_overlay() {}\n");
    git(&worktree, &["add", "gone.rs"]);
    git(&worktree, &["commit", "-q", "-m", "overlay"]);
    let (handle, result) = catch_up_overlay(
        &database_path(&worktree), Box::new(Store::open_reader(base.path()).unwrap()), &vcs,
        &worktree, false, &opts, &mut |_| {}, None,
    ).unwrap();
    assert!(result.unwrap().success);
    assert!(handle.held_paths().unwrap().contains("gone.rs"));
    drop(handle);
    git(&worktree, &["update-index", "--assume-unchanged", "gone.rs"]);
    assert!(git(&worktree, &["ls-files", "-v", "gone.rs"]).starts_with("h "));
    std::fs::remove_file(worktree.join("gone.rs")).unwrap();
    write(&root, "other.rs", "pub fn other() {}\n");
    git(&root, &["add", "other.rs"]);
    git(&root, &["commit", "-q", "-m", "move base"]);
    assert!(index_repo(&root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let (handle, result) = catch_up_overlay(
        &database_path(&worktree), Box::new(Store::open_reader(base.path()).unwrap()), &vcs,
        &worktree, false, &opts, &mut |_| {}, None,
    ).unwrap();
    assert!(result.unwrap().success);
    assert!(handle.file_by_path("gone.rs").unwrap().is_none());
}

#[test]
fn zit_own_head_untracking_of_held_files_still_on_disk_keeps_their_rows() {
    let tree = temp_tree("layer-held-untracked");
    let root = tree.root.join("base");
    write(&root, "a.rs", "pub fn a() {}\n");
    write(&root, "b.rs", "pub fn b() {}\n");
    write(&root, "keep.rs", "pub fn keep() {}\n");
    git(&root, &["init", "-q"]);
    write(&root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "base"]);
    let vcs = GitVcs::default();
    let opts = options(&vcs);
    let base = Store::open_writer(&database_path(&root)).unwrap();
    assert!(index_repo(&root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "-b", "overlay", worktree.to_str().unwrap()]);
    write(&worktree, "a.rs", "pub fn a_overlay() {}\n");
    write(&worktree, "b.rs", "pub fn b_overlay() {}\n");
    git(&worktree, &["add", "a.rs", "b.rs"]);
    git(&worktree, &["commit", "-q", "-m", "overlay"]);
    let (handle, result) = catch_up_overlay(
        &database_path(&worktree), Box::new(Store::open_reader(base.path()).unwrap()), &vcs,
        &worktree, false, &opts, &mut |_| {}, None,
    ).unwrap();
    assert!(result.unwrap().success);
    let held = handle.held_paths().unwrap();
    assert!(held.contains("a.rs") && held.contains("b.rs"));
    git(&worktree, &["rm", "-q", "--cached", "a.rs", "b.rs"]);
    git(&worktree, &["commit", "-q", "-m", "untrack"]);
    assert!(sync_current_overlay(&handle, &vcs, &worktree, None, &opts, None).unwrap().success);
    for (path, hash) in [
        ("a.rs", "9b068550dd4205dd61320373d502e0a7196f85b49751d72c2016442c242052ba"),
        ("b.rs", "b19577a81fdf7b733ab0651ab7437a636ab9113f4c4f1ea8d54e224761d42b54"),
    ] {
        assert_eq!(handle.file_by_path(path).unwrap().unwrap().content_hash, hash, "{path}");
    }
}

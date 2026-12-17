// codechi:test rit
//! Whole-folder and sparse layer skip counts over a real base index.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use ::index::overlay::catch_up_overlay;
use ::index::{
    index_repo, IndexOptions, NoSearchSink, NOT_INDEXED_IGNORED_DATA_KEY, NOT_INDEXED_IGNORED_PATHS_KEY,
    NOT_INDEXED_PASSED_OVER_DATA_KEY, NOT_INDEXED_PASSED_OVER_KEY,
};
use ::repo_state::GitVcs;
use ::store::{LayeredStore, Store};

use crate::support::{git, temp_tree, write, TempTree};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

struct Fixture {
    tree: TempTree,
    folder: PathBuf,
    base: Store,
}

impl Fixture {
    fn new(name: &str, vcs: &GitVcs) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("base");
        write(&root, "inside/a.rs", "pub fn inside() {}\n");
        write(&root, "outside/b.rs", "pub fn outside() {}\n");
        write(&root, "outside/notes.xyz", "notes\n");
        write(&root, "outside/tool.abap", "REPORT tool.\n");
        write(&root, ".gitignore", "build/\n");
        write(&root, "build/generated.rs", "pub fn ignored() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
        assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let folder = tree.root.join("folder");
        git(&tree.root, &["clone", "-q", root.to_str().unwrap(), folder.to_str().unwrap()]);
        Self { tree, folder, base }
    }

    fn catch_up(&self, vcs: &GitVcs) -> Store {
        let (layer, result) = catch_up_overlay(&self.tree.root.join("layer.db"),
            Box::new(Store::open_reader(self.base.path()).unwrap()), vcs, &self.folder, false,
            &options(vcs), &mut |_| {}, None).unwrap();
        assert!(result.is_some_and(|r| r.success));
        layer
    }
}

fn counts(store: &Store, passed_over: &str, passed_over_data: &str, ignored_data: &str) {
    for (key, expected) in [
        (NOT_INDEXED_PASSED_OVER_KEY, passed_over),
        (NOT_INDEXED_PASSED_OVER_DATA_KEY, passed_over_data),
        (NOT_INDEXED_IGNORED_DATA_KEY, ignored_data),
    ] {
        assert_eq!(store.metadata(key).unwrap().as_deref(), Some(expected), "{key}");
    }
    assert_eq!(store.metadata(NOT_INDEXED_IGNORED_PATHS_KEY).unwrap(), None);
}

#[test]
fn zit_full_tree_layer_rebuild_writes_split_counts() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-counts-full", &vcs);
    counts(&f.base, "1", "1", "1");
    write(&f.folder, ".git/info/exclude", "one/\ntwo/\n");
    write(&f.folder, "one/generated.rs", "pub fn ignored_one() {}\n");
    write(&f.folder, "two/generated.rs", "pub fn ignored_two() {}\n");
    write(&f.folder, "extra.xyz", "more notes\n");
    write(&f.folder, "extra2.xyz", "still more notes\n");
    write(&f.folder, "extra.abap", "REPORT extra.\n");
    let layer = f.catch_up(&vcs);
    counts(&layer, "2", "3", "2");
    layer.set_metadata(NOT_INDEXED_IGNORED_PATHS_KEY, "9", 1).unwrap();
    // A layer left incomplete is finished by its next catch-up with no clear, so the whole-folder walk's own finish
    // removes the retired count.
    layer.begin_index_job(1).unwrap();
    drop(layer);
    let layer = f.catch_up(&vcs);
    counts(&layer, "2", "3", "2");
}

#[test]
fn zit_layer_cleared_for_a_rebuild_keeps_no_counts_of_its_own() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-counts-cleared", &vcs);
    counts(&f.base, "1", "1", "1");
    write(&f.folder, ".git/info/exclude", "one/\ntwo/\n");
    write(&f.folder, "one/generated.rs", "pub fn ignored_one() {}\n");
    write(&f.folder, "two/generated.rs", "pub fn ignored_two() {}\n");
    write(&f.folder, "extra.xyz", "more notes\n");
    write(&f.folder, "extra2.xyz", "still more notes\n");
    write(&f.folder, "extra.abap", "REPORT extra.\n");
    let layer = f.catch_up(&vcs);
    layer.set_metadata(NOT_INDEXED_IGNORED_PATHS_KEY, "9", 1).unwrap();
    drop(layer);
    let own = LayeredStore::open_reader(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
    let layer_counts =
        [(NOT_INDEXED_PASSED_OVER_KEY, "2"), (NOT_INDEXED_PASSED_OVER_DATA_KEY, "3"), (NOT_INDEXED_IGNORED_DATA_KEY, "2")];
    for (key, expected) in layer_counts {
        assert_eq!(own.own_metadata(key).unwrap().as_deref(), Some(expected), "{key}");
    }
    assert_eq!(own.own_metadata(NOT_INDEXED_IGNORED_PATHS_KEY).unwrap().as_deref(), Some("9"));
    drop(own);

    let (layer, result) = catch_up_overlay(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap()), &vcs, &f.folder, true,
        &options(&vcs), &mut |_| {}, Some(&AtomicBool::new(true))).unwrap();
    assert!(result.is_some_and(|r| r.cancelled));
    let own = LayeredStore::open_reader(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
    for key in [
        NOT_INDEXED_PASSED_OVER_KEY,
        NOT_INDEXED_PASSED_OVER_DATA_KEY,
        NOT_INDEXED_IGNORED_DATA_KEY,
        NOT_INDEXED_IGNORED_PATHS_KEY,
    ] {
        assert_eq!(own.own_metadata(key).unwrap(), None, "{key}");
    }
    counts(&layer, "1", "1", "1");
}

#[test]
fn zit_layer_walked_full_then_sparse_drops_its_counts_and_reads_the_base() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-counts-full-then-sparse", &vcs);
    counts(&f.base, "1", "1", "1");
    write(&f.folder, ".git/info/exclude", "one/\ntwo/\n");
    write(&f.folder, "one/generated.rs", "pub fn ignored_one() {}\n");
    write(&f.folder, "two/generated.rs", "pub fn ignored_two() {}\n");
    write(&f.folder, "extra.xyz", "more notes\n");
    write(&f.folder, "extra2.xyz", "still more notes\n");
    write(&f.folder, "extra.abap", "REPORT extra.\n");
    let layer = f.catch_up(&vcs);
    counts(&layer, "2", "3", "2");
    layer.set_metadata(NOT_INDEXED_IGNORED_PATHS_KEY, "9", 1).unwrap();
    drop(layer);
    let own = LayeredStore::open_reader(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
    let layer_counts =
        [(NOT_INDEXED_PASSED_OVER_KEY, "2"), (NOT_INDEXED_PASSED_OVER_DATA_KEY, "3"), (NOT_INDEXED_IGNORED_DATA_KEY, "2")];
    for (key, expected) in layer_counts {
        assert_eq!(own.own_metadata(key).unwrap().as_deref(), Some(expected), "{key}");
    }
    assert_eq!(own.own_metadata(NOT_INDEXED_IGNORED_PATHS_KEY).unwrap().as_deref(), Some("9"));
    drop(own);

    git(&f.folder, &["sparse-checkout", "set", "inside"]);
    let (layer, result) = catch_up_overlay(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap()), &vcs, &f.folder, true,
        &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success));
    counts(&layer, "1", "1", "1");
    drop(layer);
    let own = LayeredStore::open_reader(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
    for key in [
        NOT_INDEXED_PASSED_OVER_KEY,
        NOT_INDEXED_PASSED_OVER_DATA_KEY,
        NOT_INDEXED_IGNORED_DATA_KEY,
        NOT_INDEXED_IGNORED_PATHS_KEY,
    ] {
        assert_eq!(own.own_metadata(key).unwrap(), None, "{key}");
    }
}

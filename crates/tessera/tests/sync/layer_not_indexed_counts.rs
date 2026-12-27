// codechi:test rit
//! Whole-folder and sparse layer skip counts over a real base index.

use std::sync::atomic::AtomicBool;

use ::index::overlay::{catch_up_overlay, sync_current_overlay, OVERLAY_BUILD_KEY};
use ::index::{
    NOT_INDEXED_IGNORED_DATA_KEY, NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_DATA_KEY,
    NOT_INDEXED_PASSED_OVER_KEY,
};
use ::repo_state::GitVcs;
use ::store::{LayeredStore, Store};

use crate::support::{git, options, write, Fixture};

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

    write(&f.folder, ".git/info/exclude", "one/\ntwo/\nthree/\n");
    let (layer, result) = catch_up_overlay(&f.tree.root.join("layer.db"),
        &|| Ok(Box::new(Store::open_reader(f.base.path()).unwrap())), &vcs, &f.folder,
        &options(&vcs), &mut |_| {}, Some(&AtomicBool::new(true))).unwrap();
    assert!(result.is_some_and(|r| r.cancelled));
    let own = LayeredStore::open_reader(&f.tree.root.join("layer.db"),
        Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
    for (key, expected) in layer_counts.into_iter().chain([(NOT_INDEXED_IGNORED_PATHS_KEY, "9")]) {
        assert_eq!(own.own_metadata(key).unwrap().as_deref(), Some(expected), "{key}");
        assert_eq!(layer.metadata(key).unwrap().as_deref(), Some(expected), "{key}");
    }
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
    let writes = layer.write_count().unwrap();
    drop(layer);
    let assert_full_counts = || {
        let own = LayeredStore::open_reader(&f.tree.root.join("layer.db"),
            Box::new(Store::open_reader(f.base.path()).unwrap())).unwrap();
        for (key, expected) in [
            (NOT_INDEXED_PASSED_OVER_KEY, "2"),
            (NOT_INDEXED_PASSED_OVER_DATA_KEY, "3"),
            (NOT_INDEXED_IGNORED_DATA_KEY, "2"),
            (NOT_INDEXED_IGNORED_PATHS_KEY, "9"),
        ] {
            assert_eq!(own.own_metadata(key).unwrap().as_deref(), Some(expected), "{key}");
        }
    };
    assert_full_counts();

    git(&f.folder, &["sparse-checkout", "set", "inside"]);
    let (layer, result) = catch_up_overlay(&f.tree.root.join("layer.db"),
        &|| Ok(Box::new(Store::open_reader(f.base.path()).unwrap())), &vcs, &f.folder,
        &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.is_none());
    assert_eq!(layer.write_count().unwrap(), writes);
    assert_full_counts();
    let result = sync_current_overlay(&layer, &vcs, &f.folder, None, &options(&vcs), None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    layer.set_metadata(OVERLAY_BUILD_KEY, "1", 1).unwrap();
    drop(layer);
    assert_full_counts();

    let (layer, result) = catch_up_overlay(&f.tree.root.join("layer.db"),
        &|| Ok(Box::new(Store::open_reader(f.base.path()).unwrap())), &vcs, &f.folder,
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

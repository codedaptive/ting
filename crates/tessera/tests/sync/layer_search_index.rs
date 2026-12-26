// codechi:test zit

use std::path::PathBuf;

use ::index::overlay::{catch_up_overlay, fold_in, sync_current_overlay};
use ::index::{index_repo, NoSearchSink};
use ::repo_state::GitVcs;
use ::search::search::corpus::SearchReader;
use ::store::Store;

use crate::support::{git, options, temp_tree, write, TempTree};

struct Fixture {
    tree: TempTree,
    root: PathBuf,
    folder: PathBuf,
    base: Store,
}

impl Fixture {
    fn new(name: &str, vcs: &GitVcs) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("base");
        write(&root, "base.rs", "pub fn baseonlymarker() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
        assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let folder = tree.root.join("folder");
        git(&root, &["worktree", "add", "-q", "--detach", folder.to_str().unwrap(), "HEAD"]);
        write(&folder, "layer.rs", "pub fn layeraddedmarker() {}\n");
        std::fs::create_dir_all(tree.root.join("layer-index")).unwrap();
        Self { tree, root, folder, base }
    }

    fn db(&self) -> PathBuf {
        self.tree.root.join("layer-index").join(::store::location::DATABASE_FILENAME)
    }

    fn catch_up(&self, vcs: &GitVcs) -> Store {
        let (layer, result) = catch_up_overlay(
            &self.db(), &|| Ok(Box::new(Store::open_reader(self.base.path()).unwrap())),
            vcs, &self.folder, &options(vcs), &mut |_| {}, None,
        ).unwrap();
        assert!(result.is_some_and(|r| r.success));
        layer
    }
}

fn assert_layer_search(db: &std::path::Path, layer: &Store, file: &str, name: &str) {
    let ids = SearchReader::open(db).unwrap().map(|mut reader| {
        reader.phrase_matches(&[name.to_string()], false).unwrap().ids
    }).unwrap_or_default();
    assert!(layer.nodes_by_file(file).unwrap().iter().any(|node| node.name == name && ids.contains(&node.id)),
        "layer sidecar must find {name} in {file}; search ids: {ids:?}");
    let mut reader = SearchReader::open(db).unwrap().unwrap();
    assert_eq!(reader.store_revision(), Some(layer.content_revision().unwrap()), "layer search stamp");
}

#[test]
fn zit_layer_build_searches_only_its_own_rows() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-search-build", &vcs);
    let layer = f.catch_up(&vcs);
    assert_layer_search(&f.db(), &layer, "layer.rs", "layeraddedmarker");
    let mut reader = SearchReader::open(&f.db()).unwrap().unwrap();
    assert!(reader.phrase_matches(&["baseonlymarker".into()], false).unwrap().ids.is_empty(),
        "the layer sidecar must not hold the base-only symbol");
}

#[test]
fn zit_layer_sync_updates_its_search_index() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-search-sync", &vcs);
    let layer = f.catch_up(&vcs);
    write(&f.folder, "synced.rs", "pub fn layersyncedmarker() {}\n");
    let result = sync_current_overlay(&layer, &vcs, &f.folder, None, &options(&vcs), None).unwrap();
    assert!(result.success, "{result:?}");
    assert_layer_search(&f.db(), &layer, "synced.rs", "layersyncedmarker");
}

#[test]
fn zit_layer_catch_up_after_base_moves_updates_its_search_index() {
    let vcs = GitVcs::default();
    let f = Fixture::new("layer-search-base-moved", &vcs);
    drop(f.catch_up(&vcs));
    write(&f.root, "moved.rs", "pub fn basemovedmarker() {}\n");
    git(&f.root, &["add", "."]);
    git(&f.root, &["commit", "-q", "-m", "base moves"]);
    let result = fold_in(&f.root, &f.base, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap();
    assert!(result.is_some_and(|r| r.success));
    write(&f.folder, "layer.rs", "pub fn layermovedmarker() {}\n");
    let layer = f.catch_up(&vcs);
    assert_layer_search(&f.db(), &layer, "layer.rs", "layermovedmarker");
}

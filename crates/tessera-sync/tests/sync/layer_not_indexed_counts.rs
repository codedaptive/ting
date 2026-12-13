//! Whole-folder and sparse layer skip counts over a real base index.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use ::index_overlay::catch_up_overlay;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_status::{NOT_INDEXED_IGNORED_DATA_KEY, NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_DATA_KEY, NOT_INDEXED_PASSED_OVER_KEY};
use ::repo_state_git::GitVcs;
use ::store_overlay::LayeredStore;
use ::store_handle::Store;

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
        crate::support::clone_head(&root, &folder);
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

mod counts;

pub(crate) fn cases(cases: &mut crate::Cases) {
    counts::cases(cases);
}

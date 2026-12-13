//! Catch-up of an overlay whose folder's scope changed without a watcher.

use std::path::PathBuf;

use ::index_overlay::catch_up_overlay;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_git::INDEXED_AT_COMMIT_KEY;
use ::repo_state_git::GitVcs;
use ::source_files_validation::PROJECT_CONFIG_FILENAME;
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use ::store_types::StoreBatch;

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
        write(&root, "keep.rs", "pub fn keep() {}\n");
        write(&root, "out.rs", "pub fn out() {}\n");
        git(&root, &["init", "-q"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let base = Store::open_writer(&tree.root.join("base.db")).unwrap();
        assert!(index_repo(&root, &base, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let folder = tree.root.join("folder");
        crate::support::clone_head(&root, &folder);
        write(&folder, ".git/info/exclude", "new.rs\n");
        write(&folder, "new.rs", "pub fn new_file() {}\n");
        Self { tree, folder, base }
    }

    fn catch_up(&self, vcs: &GitVcs) -> (Store, Option<::index_sync::SyncResult>) {
        catch_up_overlay(&self.tree.root.join("layer.db"), Box::new(Store::open_reader(self.base.path()).unwrap()),
            vcs, &self.folder, false, &options(vcs), &mut |_| {}, None).unwrap()
    }
}

fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn scope_file_edit_rebuilds_the_merged_view(name: &str, path: &str, contents: &str) {
    let vcs = GitVcs::default();
    let f = Fixture::new(name, &vcs);
    let (layer, result) = f.catch_up(&vcs);
    assert!(result.unwrap().success);
    assert!(layer.file_by_path("out.rs").unwrap().is_some());
    drop(layer);
    write(&f.folder, path, contents);
    let (layer, result) = f.catch_up(&vcs);
    assert!(result.is_some_and(|r| r.success), "scope edit must rebuild the current layer: {path}");
    assert!(layer.file_by_path("out.rs").unwrap().is_none(), "{path}");
    let cold = Store::open_writer(&f.tree.root.join("cold.db")).unwrap();
    let cold_options = IndexOptions {
        scan: Some(::watcher::project_index::project_scan_config(&f.folder, None)), ..options(&vcs)
    };
    assert!(index_repo(&f.folder, &cold, &cold_options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(files(&layer), files(&cold), "{path}");
}

fn mark_layer_current_without_digest(layer: LayeredStore, pin: &str, folder: &std::path::Path) {
    layer.begin_index_job(1_000).unwrap();
    layer.write_batch_with_metadata(&StoreBatch::default(), &[
        (::store_schema::BASE_CONTENT_REVISION_KEY, pin),
        (INDEXED_AT_COMMIT_KEY, &git(folder, &["rev-parse", "HEAD"])),
    ], 1_000).unwrap();
    layer.into_store().finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
}

mod digest;

pub(crate) fn cases(cases: &mut crate::Cases) {
    digest::cases(cases);
}

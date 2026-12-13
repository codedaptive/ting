//! Rule 11, Scope files: catch-up sees ignore-rule edits made while nothing watched.

use std::io::Write;
use std::path::Path;

use ::index_overlay::sync_base;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::index_git::SCOPE_DIGEST_KEY;
use ::repo_state_git::{GitVcs, Vcs};
use ::store_location::database_path;
use ::store_handle::Store;

use crate::support::{git, snapshot, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn fixture(root: &Path, vcs: &GitVcs, excludes: Option<&Path>) -> Store {
    write(root, "edit.rs", "pub fn edit() {}\n");
    write(root, "one.rs", "pub fn one() {}\n");
    write(root, "gen.rs", "pub fn generated() {}\n");
    git(root, &["init", "-q"]);
    if let Some(excludes) = excludes {
        git(root, &["config", "core.excludesFile", excludes.to_str().unwrap()]);
    }
    git(root, &["add", "edit.rs", "one.rs", "gen.rs"]);
    git(root, &["commit", "-q", "-m", "fixture"]);
    let store = Store::open_writer(&database_path(root)).unwrap();
    assert!(index_repo(root, &store, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert!(store.file_by_path("gen.rs").unwrap().is_some());
    store
}

fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn answers(store: &Store) -> Vec<String> {
    let records: std::collections::HashSet<String> = store.all_files().unwrap().iter().map(|f| format!("{f:?}")).collect();
    snapshot(store).into_iter().filter(|row| !records.contains(row)).collect()
}

fn catch_up_and_compare(root: &Path, cold_path: &Path, store: &Store, vcs: &GitVcs) {
    write(root, "edit.rs", "pub fn edited() {}\n");
    let cold = Store::open_writer(cold_path).unwrap();
    assert!(index_repo(root, &cold, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert!(cold.file_by_path("gen.rs").unwrap().is_none(), "cold build included excluded gen.rs");

    let result = sync_base(root, store, &mut None, vcs, &options(vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(store.file_by_path("gen.rs").unwrap().is_none(), "excluded gen.rs remains indexed after catch-up");
    assert_eq!(files(store), files(&cold));
    assert_eq!(answers(store), answers(&cold));
}

mod exclusions;

pub(crate) fn cases(cases: &mut crate::Cases) {
    exclusions::cases(cases);
}

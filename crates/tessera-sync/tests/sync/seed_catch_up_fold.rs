//! A seeded worktree catches up by folding the paths that changed (the whole tree when one is a scope file) and answers as a cold build does. A left-over incomplete mark and `index_state` "indexing" end complete.

use ::builder_seed::seed_from_sibling;
use ::index_overlay::sync_base;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::index_status::INDEX_STATE_KEY;
use ccvcslib::{GitVcs, Vcs};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::database_path;
use ::graph_data::{IndexCompletion, StoreBatch};
use ::store_handle::Store;
use std::path::Path;
use std::time::Duration;

use crate::support::{git, snapshot, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn seeded_store(root: &Path, vcs: &GitVcs) -> Store {
    let source = root.join("source");
    let target = root.join("target");
    for (path, body) in [
        ("edit.rs", "pub fn edit() {}\n"),
        ("one.rs", "pub fn one() {}\n"),
        ("two.rs", "pub fn two() {}\n"),
        ("three.rs", "pub fn three() {}\n"),
        ("gen.rs", "pub fn generated() {}\n"),
    ] {
        write(&source, path, body);
    }
    git(&source, &["init", "-q"]);
    write(&source, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    let source_store = Store::open_writer(&database_path(&source)).unwrap();
    assert!(index_repo(&source, &source_store, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    source_store.close().unwrap();
    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    seed_from_sibling(&target, &source, None, None).unwrap();
    match_scope_files(&source, &target, vcs);
    Store::open_writer(&database_path(&target)).unwrap()
}

/// Gives the linked worktree `target` the source's ignore-rule contents: its own `info/exclude` sits at another path
/// and starts absent, so without this its scope digest differs from the seeded one and the first catch-up walks the
/// whole tree (server spec rule 11) instead of folding.
fn match_scope_files(source: &Path, target: &Path, vcs: &GitVcs) {
    let from = vcs.ignore_rule_files(source).unwrap();
    let to = vcs.ignore_rule_files(target).unwrap();
    for (from, to) in from.iter().zip(&to).filter(|(from, to)| from != to) {
        if let Ok(bytes) = std::fs::read(from) {
            std::fs::create_dir_all(to.parent().unwrap()).unwrap();
            std::fs::write(to, bytes).unwrap();
        }
    }
}

fn assert_cold(root: &Path, store: &Store, vcs: &GitVcs) {
    let cold = Store::open_writer(&root.join("cold.db")).unwrap();
    assert!(index_repo(&root.join("target"), &cold, &options(vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(files(store), files(&cold));
    assert_eq!(answers(store), answers(&cold));
}

/// Each file record without `modified_at`: the seed copies the sibling's rows, and a fold does not read the files it
/// leaves, so their stored times stay the sibling checkout's.
fn files(store: &Store) -> Vec<(String, String, ::shared_model::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

/// The snapshot's nodes, edges, references and pending count (`crate::support::snapshot`): its file record rows left
/// out (`files` compares them).
fn answers(store: &Store) -> Vec<String> {
    let records: std::collections::HashSet<String> = store.all_files().unwrap().iter().map(|f| format!("{f:?}")).collect();
    snapshot(store).into_iter().filter(|row| !records.contains(row)).collect()
}

mod scope;
mod reconciliation;

pub(crate) fn cases(cases: &mut crate::Cases) {
    scope::cases(cases);
    reconciliation::cases(cases);
}

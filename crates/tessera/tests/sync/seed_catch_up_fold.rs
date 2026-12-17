// codechi:test rit
//! A seeded worktree catches up by folding the paths that changed (the whole tree when one is a scope file) and answers as a cold build does. A left-over incomplete mark and `index_state` "indexing" end complete.

use ::builder::seed::seed_from_sibling;
use ::index::overlay::sync_base;
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY, INDEX_STATE_KEY};
use ::repo_state::{GitVcs, Vcs};
use ::store::location::DEFAULT_INDEX_DIR;
use ::store::{location::database_path, IndexCompletion, Store, StoreBatch};
use std::path::Path;
use std::time::Duration;

use crate::support::{git, snapshot, temp_tree, write};

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

#[test]
fn zit_seed_catch_up_syncs_the_uncommitted_edit_at_an_unmoved_head() {
    let tree = temp_tree("seed-catch-up-fold");
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    for (path, body) in [
        ("edit.rs", "pub fn edit() {}\n"),
        ("one.rs", "pub fn one() {}\n"),
        ("two.rs", "pub fn two() {}\n"),
        ("three.rs", "pub fn three() {}\n"),
    ] {
        write(&source, path, body);
    }
    git(&source, &["init", "-q"]);
    write(&source, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    let head = git(&source, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let source_store = Store::open_writer(&database_path(&source)).unwrap();
    assert!(index_repo(&source, &source_store, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    source_store.close().unwrap();

    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    seed_from_sibling(&target, &source, None, None).unwrap();
    match_scope_files(&source, &target, &vcs);
    write(&target, "edit.rs", "pub fn edited() {}\n");

    let store = Store::open_writer(&database_path(&target)).unwrap();
    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["edit.rs"]);
    assert!(result.added.is_empty());
    assert!(result.removed.is_empty());
    // HEAD has not moved, so the catch-up is the whole-tree sync: it checks all four files and re-extracts the edit.
    assert_eq!(result.files_checked, 4, "files_checked={}, re-extracted={}", result.files_checked, result.extraction.files_discovered);
    assert_eq!(result.extraction.files_discovered, 1);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));

    let cold = Store::open_writer(&tree.root.join("cold.db")).unwrap();
    assert!(index_repo(&target, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(files(&store), files(&cold));
    assert_eq!(answers(&store), answers(&cold));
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

#[test]
fn zit_seed_catch_up_a_dirty_gitignore_drops_the_rows_it_excludes() {
    let tree = temp_tree("seed-catch-up-ignore");
    let vcs = GitVcs::default();
    let store = seeded_store(&tree.root, &vcs);
    let target = tree.root.join("target");
    assert!(store.file_by_path("gen.rs").unwrap().is_some());
    write(&target, ".gitignore", "gen.rs\n");

    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(store.file_by_path("gen.rs").unwrap().is_none(), "excluded file remains indexed");
    assert_cold(&tree.root, &store, &vcs);
}

#[test]
fn zit_seed_catch_up_a_held_gitignore_reverted_folds_back() {
    let tree = temp_tree("seed-catch-up-ignore-revert");
    let vcs = GitVcs::default();
    let store = seeded_store(&tree.root, &vcs);
    let target = tree.root.join("target");
    write(&target, ".gitignore", "gen.rs\n");

    let first = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(first.success, "{first:?}");
    assert!(store.file_by_path("gen.rs").unwrap().is_none());
    assert_cold(&tree.root, &store, &vcs);

    std::fs::remove_file(target.join(".gitignore")).unwrap();
    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(store.file_by_path("gen.rs").unwrap().is_some());
    assert_cold(&tree.root, &store, &vcs);
}

#[test]
fn zit_seed_catch_up_a_committed_gitignore_drops_the_rows_it_excludes() {
    let tree = temp_tree("seed-catch-up-ignore-committed");
    let vcs = GitVcs::default();
    let store = seeded_store(&tree.root, &vcs);
    let target = tree.root.join("target");
    write(&target, ".gitignore", "gen.rs\n");
    git(&target, &["add", ".gitignore"]);
    git(&target, &["commit", "-q", "-m", "ignore generated file"]);
    let head = git(&target, &["rev-parse", "HEAD"]);

    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(store.file_by_path("gen.rs").unwrap().is_none());
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    assert_cold(&tree.root, &store, &vcs);
}

#[test]
fn zit_done15_seed_catch_up_closes_a_left_over_incomplete_mark() {
    for (name, path, body, incomplete_mark) in [
        ("a .gitignore fold closes a leftover indexing state", ".gitignore", "gen.rs\n", false),
        ("an incomplete mark left set is cleared by the whole-tree sync", "edit.rs", "pub fn edited() {}\n", true),
    ] {
        let tree = temp_tree(&format!("seed-catch-up-state-{path}"));
        let vcs = GitVcs::default();
        let store = seeded_store(&tree.root, &vcs);
        let target = tree.root.join("target");
        if incomplete_mark {
            store.begin_index_job(1).unwrap();
        }
        store.set_metadata(INDEX_STATE_KEY, "indexing", 1).unwrap();
        write(&target, path, body);

        let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
        assert!(result.success, "{name}: {result:?}");
        assert_eq!(store.metadata(INDEX_STATE_KEY).unwrap().as_deref(), Some("complete"), "{name}");
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete, "{name}");
    }
}

#[test]
fn zit_seed_catch_up_heals_a_zero_node_row_on_the_fold_path() {
    let tree = temp_tree("seed-catch-up-heal");
    let vcs = GitVcs::default();
    let store = seeded_store(&tree.root, &vcs);
    let target = tree.root.join("target");
    let before = store.file_by_path("one.rs").unwrap().unwrap();
    assert!(!store.nodes_by_file("one.rs").unwrap().is_empty());
    store.delete_file_rows("one.rs").unwrap();
    let wiped = ::shared::FileRecord { node_count: 0, errors: None, ..before };
    store.write_batch(&StoreBatch { files: &[wiped], ..StoreBatch::default() }).unwrap();
    write(&target, "edit.rs", "pub fn edited() {}\n");
    // A commit moves HEAD off the seeded revision, so the catch-up folds rather than syncing the whole tree.
    git(&target, &["commit", "-q", "-am", "edit"]);

    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(result.files_checked < 4, "fold checked the whole tree: {result:?}");
    assert!(!store.nodes_by_file("one.rs").unwrap().is_empty(), "wiped file was not re-extracted");
    assert_cold(&tree.root, &store, &vcs);
}

#[test]
fn zit_seed_catch_up_a_reverted_edit_syncs_back_to_the_cold_answers() {
    let tree = temp_tree("seed-catch-up-revert");
    let vcs = GitVcs::default();
    let store = seeded_store(&tree.root, &vcs);
    let target = tree.root.join("target");
    write(&target, "edit.rs", "pub fn edited() {}\n");
    let first = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(first.success, "{first:?}");
    assert_eq!(first.modified, ["edit.rs"]);

    let edit = target.join("edit.rs");
    let modified = std::fs::metadata(&edit).unwrap().modified().unwrap();
    write(&target, "edit.rs", "pub fn edit() {}\n");
    std::fs::File::options().write(true).open(&edit).unwrap().set_modified(modified + Duration::from_secs(3600)).unwrap();
    assert!(git(&target, &["status", "--porcelain"]).is_empty());
    let result = sync_base(&target, &store, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["edit.rs"], "only the reverted file is extracted again: {result:?}");
    assert_cold(&tree.root, &store, &vcs);
}

/// Each file record without `modified_at`: the seed copies the sibling's rows, and a fold does not read the files it
/// leaves, so their stored times stay the sibling checkout's.
fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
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

//! Completion and recovery of real index jobs.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ::index_overlay::{catch_up_overlay, fold_in, FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use ::index_project::sync_project_with_store;
use ::index_project::{build_project_index, sync_project_index};
use ::index_types::IndexOptions;
use index_data::{IndexPhase, IndexProgress};
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ::index_git::{INDEXED_DIRTY_PATHS_KEY, SCOPE_DIGEST_KEY};
use ccvcslib::GitVcs;
use ::resolve_base_snapshot::MODULE_CONFIG_METADATA_KEY;
use ::search_sidecar::search_sidecar_path;
use ::search_writer::SearchWriter;
use ::shared_model::{FileRecord, Language};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::{DATABASE_FILENAME};
use ::store_location::database_path;
use ::graph_data::{IndexCompletion, StoreBatch};
use ::store_handle::Store;
use ::watcher_bursts::ChangeSet;
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

fn repository(root: &Path) {
    for (path, body) in [("a.rs", "pub fn old_a() {}\n"), ("b.rs", "pub fn old_b() {}\n"), ("c.rs", "pub fn old_c() {}\n")] {
        write(root, path, body);
    }
    git(root, &["init", "-q"]);
    write(root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "initial"]);
}

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

fn edit_and_commit(root: &Path) -> String {
    for (path, body) in [("a.rs", "pub fn new_a() {}\n"), ("b.rs", "pub fn new_b() {}\n"), ("c.rs", "pub fn new_c() {}\n")] {
        write(root, path, body);
    }
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "changes"]);
    git(root, &["rev-parse", "HEAD"])
}

fn step_mark_cases(cases: &mut crate::Cases) {
    for (name, before, hook, changed, calls) in [
        ("zit_step_complete_does_not_mark", IndexCompletion::Complete, false, true, 0),
        ("zit_step_incomplete_does_not_mark", IndexCompletion::Incomplete, false, true, 0),
        ("zit_step_unrecorded_does_not_mark", IndexCompletion::Unrecorded, false, true, 0),
        ("zit_step_hook_runs_once_for_multiple_writes", IndexCompletion::Complete, true, true, 1),
        ("zit_step_hook_is_not_called_without_writes", IndexCompletion::Complete, true, false, 0),
    ] {
        cases.check(name, move || {
            let tree = temp_tree(name);
            let root = tree.root.join("repo");
            repository(&root);
            let vcs = GitVcs::default();
            let db = database_path(&root);
            if before != IndexCompletion::Unrecorded {
                assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
            }
            let store = Store::open_writer(&db).unwrap();
            if before == IndexCompletion::Incomplete {
                store.begin_index_job(1).unwrap();
            }
            assert_eq!(store.own_completion().unwrap(), before);
            if changed {
                write(&root, "a.rs", "pub fn changed_a() {}\n");
                write(&root, "b.rs", "pub fn changed_b() {}\n");
            }
            let count = std::cell::Cell::new(0);
            let begin = || { count.set(count.get() + 1); Ok(()) };
            let opts = IndexOptions { job_step: true, step_begin: if hook { Some(&begin) } else { None }, ..options(&vcs) };
            let changes = ChangeSet { changed: vec!["a.rs".into(), "b.rs".into()], ..Default::default() };
            let result = ::index_engine::sync_paths(&root, &store, &changes, &opts, None, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap();
            assert!(result.success, "{result:?}");
            assert_eq!(count.get(), calls);
            assert_eq!(store.own_completion().unwrap(), before);
            if changed {
                assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_a"));
                assert!(store.nodes_by_file("b.rs").unwrap().iter().any(|node| node.name == "changed_b"));
            }
        });
    }
}

#[test]
fn zit_step_hook_error_is_returned_and_next_sync_retries() {
    let tree = temp_tree("step-hook-retry");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    write(&root, "a.rs", "pub fn changed_a() {}\n");
    let count = std::cell::Cell::new(0);
    let begin = || {
        count.set(count.get() + 1);
        if count.get() == 1 { Err(::store_kit::StoreError::ReadOnly) } else { Ok(()) }
    };
    let opts = IndexOptions { job_step: true, step_begin: Some(&begin), ..options(&vcs) };
    let changes = ChangeSet { changed: vec!["a.rs".into()], ..Default::default() };
    let run = || ::index_engine::sync_paths(&root, &store, &changes, &opts, None, &mut ::index_search::NoSearchSink, &mut |_| {}, None);
    assert!(matches!(run(), Err(::store_kit::StoreError::ReadOnly)));
    assert_eq!(count.get(), 1);
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(run().unwrap().success);
    assert_eq!(count.get(), 2);
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_a"));
}

fn freshness_snapshot(db: &Path) -> (IndexCompletion, u64, u64, [Option<String>; 6]) {
    let store = Store::open_reader(db).unwrap();
    let snapshot = (
        store.completion().unwrap(),
        store.write_count().unwrap(),
        store.revision().unwrap(),
        [INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, ::index_status::INDEX_STATE_KEY, FOLD_IN_KEY, MODULE_CONFIG_METADATA_KEY, SCOPE_DIGEST_KEY]
            .map(|key| store.metadata(key).unwrap()),
    );
    store.close().unwrap();
    snapshot
}

mod jobs;
mod recovery;
mod cancellation;
mod builder;
mod reads;

pub(crate) fn cases(cases: &mut crate::Cases) {
    jobs::cases(cases);
    recovery::cases(cases);
    cancellation::cases(cases);
    builder::cases(cases);
    reads::cases(cases);
}

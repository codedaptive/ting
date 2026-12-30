// codechi:test rit
//! Completion and recovery of real index jobs.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ::index::overlay::{catch_up_overlay, fold_in, sync_current_overlay, FOLD_IN_KEY, OVERLAY_BUILD_KEY};
use ::index::project_index::sync_project_with_store;
use ::index::{build_project_index, sync_project_index, IndexOptions, IndexPhase, IndexProgress, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, SCOPE_DIGEST_KEY};
use ::repo_state::GitVcs;
use ::resolve_base::module_config::MODULE_CONFIG_METADATA_KEY;
use ::search::search::corpus::SearchWriter;
use ::shared::{FileRecord, Language};
use ::store::location::{DATABASE_FILENAME, DEFAULT_INDEX_DIR};
use ::store::location::search_index_file_path;
use ::store::{location::database_path, IndexCompletion, Store, StoreBatch};
use ::watcher::ChangeSet;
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

#[test]
fn zit_cold_build_finishes_before_the_search_stamp() {
    let tree = temp_tree("freshness-cold");
    let root = tree.root.join("repo");
    repository(&root);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    let mut first_storing = None;
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Storing && first_storing.is_none() {
            first_storing = Some(Store::open_reader(&db).unwrap().completion().unwrap());
        }
    };
    let result = build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut progress, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(first_storing, Some(IndexCompletion::Incomplete));
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), 1);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    assert_eq!(store.metadata(::index::INDEX_STATE_KEY).unwrap().as_deref(), Some("complete"));
    assert!(store.metadata(::index::INDEXED_WITH_VERSION_KEY).unwrap().is_some());
    assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
}

#[test]
fn zit_whole_tree_sync_finishes_before_the_search_stamp() {
    let tree = temp_tree("freshness-sync");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let before = Store::open_reader(&db).unwrap().write_count().unwrap();
    let head = edit_and_commit(&root);
    let mut first_storing = None;
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Storing && first_storing.is_none() {
            first_storing = Some(Store::open_reader(&db).unwrap().completion().unwrap());
        }
    };
    let result = sync_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut progress, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(first_storing, Some(IndexCompletion::Incomplete));
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), before + 1);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
}

#[test]
fn zit_fold_in_finishes_one_job_on_the_base() {
    let tree = temp_tree("freshness-fold");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    assert!(sync_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(git(&root, &["rev-parse", "HEAD"])));
    let before = store.write_count().unwrap();
    let head = edit_and_commit(&root);
    let result = fold_in(&root, &store, &vcs, &options(&vcs), &mut None, &mut |_| {}, None).unwrap().unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), before + 1);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    assert!(store.metadata(FOLD_IN_KEY).unwrap().unwrap_or_default().is_empty());
}

#[test]
fn zit_catch_up_overlay_finishes_one_job_on_the_layer() {
    let tree = temp_tree("freshness-overlay");
    let root = tree.root.join("base");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let base = Store::open_reader(&db).unwrap();
    let before = base.write_count().unwrap();
    let worktree = tree.root.join("worktree");
    git(&root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
    write(&worktree, "a.rs", "pub fn changed_in_worktree() {}\n");
    let (overlay, result) = catch_up_overlay(&tree.root.join("overlay.db"), &|| Ok(Box::new(Store::open_reader(&db).unwrap())),
        &vcs, &worktree, &options(&vcs), &mut |_| {}, None).unwrap();
    let result = result.unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert!(overlay.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_in_worktree"));
    assert_eq!(overlay.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(overlay.write_count().unwrap(), 1);
    assert!(overlay.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
    drop(overlay);
    write(&worktree, "a.rs", "pub fn changed_again() {}\n");
    let (overlay, result) = catch_up_overlay(&tree.root.join("overlay.db"), &|| Ok(Box::new(Store::open_reader(&db).unwrap())),
        &vcs, &worktree, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.is_none());
    assert_eq!(overlay.write_count().unwrap(), 1);
    let nodes = overlay.nodes_by_file("a.rs").unwrap();
    assert!(nodes.iter().any(|node| node.name == "changed_in_worktree"));
    assert!(!nodes.iter().any(|node| node.name == "changed_again"));
    let result = sync_current_overlay(&overlay, &vcs, &worktree, None, &options(&vcs), None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert!(overlay.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_again"));
    assert_eq!(overlay.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(overlay.write_count().unwrap(), 2);
    assert_eq!(base.write_count().unwrap(), before);
}

#[test]
fn zit_cancelled_sync_is_incomplete_and_named_sync_recovers_the_whole_tree() {
    let tree = temp_tree("freshness-cancel");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    // One more empty finish, so `before` is the write count of a finished index.
    store.finish_index_job(&StoreBatch::default(), &[], 1).unwrap();
    let before = store.write_count().unwrap();
    edit_and_commit(&root);
    let cancel = AtomicBool::new(false);
    let mut progress = |p: &IndexProgress| {
        if p.phase == IndexPhase::Storing && p.total > 0 && p.current == 1 {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let mut search = None;
    let result = sync_project_with_store(&root, &store, &mut search, &full, &options(&vcs), &mut progress, Some(&cancel)).unwrap();
    assert!(cancel.load(Ordering::SeqCst) && result.cancelled, "{result:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), before);
    // The named path differs from whichever file the interrupted job stored first.
    let first = ["a.rs", "b.rs", "c.rs"].into_iter().find(|path| {
        store.nodes_by_file(path).unwrap().iter().any(|node| node.name.starts_with("new_"))
    }).unwrap();
    let other = if first == "c.rs" { "b.rs" } else { "c.rs" };
    let named = ChangeSet { changed: vec![other.into()], ..ChangeSet::default() };
    let result = sync_project_with_store(&root, &store, &mut search, &named, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), before + 1);
    for (path, name) in [("a.rs", "new_a"), ("b.rs", "new_b"), ("c.rs", "new_c")] {
        assert!(store.nodes_by_file(path).unwrap().iter().any(|node| node.name == name), "{path} missing {name}");
    }
}

macro_rules! step_mark_case {
    ($name:ident, $before:expr, $hook:expr, $changed:expr, $calls:expr) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let root = tree.root.join("repo");
            repository(&root);
            let vcs = GitVcs::default();
            let db = database_path(&root);
            if $before != IndexCompletion::Unrecorded {
                assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
            }
            let store = Store::open_writer(&db).unwrap();
            if $before == IndexCompletion::Incomplete {
                store.begin_index_job(1).unwrap();
            }
            assert_eq!(store.own_completion().unwrap(), $before);
            if $changed {
                write(&root, "a.rs", "pub fn changed_a() {}\n");
                write(&root, "b.rs", "pub fn changed_b() {}\n");
            }
            let count = std::cell::Cell::new(0);
            let begin = || { count.set(count.get() + 1); Ok(()) };
            let opts = IndexOptions { job_step: true, step_begin: if $hook { Some(&begin) } else { None }, ..options(&vcs) };
            let changes = ChangeSet { changed: vec!["a.rs".into(), "b.rs".into()], ..Default::default() };
            let result = ::index::sync_paths(&root, &store, &changes, &opts, None, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap();
            assert!(result.success, "{result:?}");
            assert_eq!(count.get(), $calls);
            assert_eq!(store.own_completion().unwrap(), $before);
            if $changed {
                assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_a"));
                assert!(store.nodes_by_file("b.rs").unwrap().iter().any(|node| node.name == "changed_b"));
            }
        }
    };
}
step_mark_case!(zit_step_complete_does_not_mark, IndexCompletion::Complete, false, true, 0);
step_mark_case!(zit_step_incomplete_does_not_mark, IndexCompletion::Incomplete, false, true, 0);
step_mark_case!(zit_step_unrecorded_does_not_mark, IndexCompletion::Unrecorded, false, true, 0);
step_mark_case!(zit_step_hook_runs_once_for_multiple_writes, IndexCompletion::Complete, true, true, 1);
step_mark_case!(zit_step_hook_is_not_called_without_writes, IndexCompletion::Complete, true, false, 0);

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
        if count.get() == 1 { Err(::store::StoreError::ReadOnly) } else { Ok(()) }
    };
    let opts = IndexOptions { job_step: true, step_begin: Some(&begin), ..options(&vcs) };
    let changes = ChangeSet { changed: vec!["a.rs".into()], ..Default::default() };
    let run = || ::index::sync_paths(&root, &store, &changes, &opts, None, &mut ::index::NoSearchSink, &mut |_| {}, None);
    assert!(matches!(run(), Err(::store::StoreError::ReadOnly)));
    assert_eq!(count.get(), 1);
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(run().unwrap().success);
    assert_eq!(count.get(), 2);
    assert_eq!(store.own_completion().unwrap(), IndexCompletion::Complete);
    assert!(store.nodes_by_file("a.rs").unwrap().iter().any(|node| node.name == "changed_a"));
}

#[test]
fn zit_a_named_sync_on_an_unrecorded_index_checks_the_whole_tree() {
    let tree = temp_tree("freshness-unrecorded-named");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(&root)).unwrap();
    let files: Vec<_> = ["a.rs", "b.rs", "c.rs"].into_iter().map(|path| FileRecord {
        path: path.into(), content_hash: "old".into(), language: Language::Rust,
        size: 1, modified_at: 0, indexed_at: 1, node_count: 0, errors: None, test_level: None, generated: None,
        reads_env: None,
    }).collect();
    store.write_batch(&StoreBatch { files: &files, ..StoreBatch::default() }).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
    let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let mut first_completion = None;
    let mut progress = |_: &IndexProgress| {
        if first_completion.is_none() {
            first_completion = Some(store.own_completion().unwrap());
        }
    };
    let result = sync_project_with_store(&root, &store, &mut None, &named, &options(&vcs), &mut progress, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(first_completion, Some(IndexCompletion::Incomplete));
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    for (path, name) in [("b.rs", "old_b"), ("c.rs", "old_c")] {
        assert!(store.nodes_by_file(path).unwrap().iter().any(|node| node.name == name), "{path} missing {name}");
    }
}

#[test]
fn zit_freshness_u1b_an_idle_named_sync_with_git_leaves_the_revision() {
    let tree = temp_tree("freshness-idle-named");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    let revision = store.revision().unwrap();
    let write_count = store.write_count().unwrap();
    let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    let result = ::index::sync_paths(&root, &store, &named, &options(&vcs), None, &mut search, &mut |_| {}, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(store.revision().unwrap(), revision);
    assert_eq!(store.write_count().unwrap(), write_count);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
}

#[test]
fn zit_freshness_u1b_a_no_row_whole_tree_sync_stays_complete() {
    let tree = temp_tree("freshness-empty-whole-tree");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    let before = store.write_count().unwrap();
    let mut first_completion = None;
    let mut progress = |_: &IndexProgress| {
        if first_completion.is_none() {
            first_completion = Some(store.completion().unwrap());
        }
    };
    let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let result = sync_project_with_store(&root, &store, &mut None, &full, &options(&vcs), &mut progress, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(first_completion, Some(IndexCompletion::Complete));
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), before);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
}

#[test]
fn zit_freshness_u1b_a_whole_tree_sync_cut_before_its_first_row_leaves_the_last_finished_state() {
    let tree = temp_tree("freshness-cancel-before-row");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let head = git(&root, &["rev-parse", "HEAD"]);
    edit_and_commit(&root);
    let store = Store::open_writer(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    let before = store.write_count().unwrap();
    let cancel = AtomicBool::new(false);
    let mut progress = |p: &IndexProgress| {
        if !cancel.load(Ordering::SeqCst) {
            assert_eq!(p.phase, IndexPhase::Scanning);
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let full = ChangeSet { full_rescan: true, ..ChangeSet::default() };
    let result = sync_project_with_store(&root, &store, &mut None, &full, &options(&vcs), &mut progress, Some(&cancel)).unwrap();
    assert!(result.cancelled, "{result:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), before);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
}

#[test]
fn zit_freshness_u1b_cancelled_named_sync_cannot_clear_commit_on_complete_index() {
    let tree = temp_tree("freshness-cancel-untrusted-dirty");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, "", 1).unwrap();
    let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let cancel = AtomicBool::new(true);
    let result = sync_project_with_store(&root, &store, &mut None, &named, &options(&vcs), &mut |_| {}, Some(&cancel)).unwrap();
    assert!(result.cancelled, "{result:?}");
    let commit = store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
    assert_eq!(commit, head);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
}

#[test]
fn zit_freshness_u1b_a_no_row_named_sync_with_an_untrusted_set_records_no_commit_without_a_job() {
    let tree = temp_tree("freshness-finish-untrusted-dirty");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let store = Store::open_writer(&db).unwrap();
    let head = git(&root, &["rev-parse", "HEAD"]);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head.clone()));
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, "", 1).unwrap();
    let before = store.write_count().unwrap();
    let named = ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() };
    let result = sync_project_with_store(&root, &store, &mut None, &named, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success && !result.cancelled, "{result:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), before);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(String::new()));
}

#[test]
fn zit_builder_catches_up_an_unrecorded_index_when_first_held() {
    let tree = temp_tree("freshness-unrecorded");
    let root = tree.root.join("repo");
    repository(&root);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let file = FileRecord { path: "a.rs".into(), content_hash: "old".into(), language: Language::Rust,
        size: 1, modified_at: 0, indexed_at: 1, node_count: 0, errors: None, test_level: None, generated: None,
        reads_env: None };
    store.write_batch(&StoreBatch { files: &[file], ..StoreBatch::default() }).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
    store.close().unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root_text = root.to_string_lossy().into_owned();
    assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), 1);
    assert!(jobs.ended_ok("catch-up", &root_text));
    assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&format!(" job start catch-up {root_text}"))).count(), 1);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_a_failed_first_open_catch_up_is_queued_again_by_the_next_request() {
    // `caughtUp` only waits (it returns once the catch-up failed for good); the next `ensure` queues it again.
    {
        let next = "ensure";
        let tree = temp_tree("freshness-retry-failed-catch-up");
        let root = tree.root.join("repo");
        repository(&root);
        let db = database_path(&root);
        let vcs = GitVcs::default();
        assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
        let store = Store::open_writer(&db).unwrap();
        store.begin_index_job(1).unwrap();
        store.set_metadata(::store::schema::WRITE_COUNT_KEY, "not-a-count", 1).unwrap();
        store.close().unwrap();
        let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
        let root_text = root.to_string_lossy().into_owned();
        assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        let start = format!(" job start catch-up {root_text}");
        let failed = format!(" job end catch-up {root_text} failed:");
        assert!(jobs.all().iter().any(|line| line.contains(&failed)), "{next}: {:?}", jobs.all());
        assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 1, "{next}");
        assert_eq!(Store::open_reader(&db).unwrap().completion().unwrap(), IndexCompletion::Incomplete);
        let store = Store::open_writer(&db).unwrap();
        store.set_metadata(::store::schema::WRITE_COUNT_KEY, "1", 1).unwrap();
        store.close().unwrap();
        assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 1, "{next}: unsolicited retry");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 1, "{next}: caughtUp queued a retry");
        assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
        assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
        assert_eq!(jobs.all().iter().filter(|line| line.ends_with(&start)).count(), 2, "{next}: next request must start one catch-up");
        assert!(jobs.wait_ended_ok("catch-up", &root_text));
        let store = Store::open_reader(&db).unwrap();
        assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
        assert_eq!(store.write_count().unwrap(), 2);
        wire.close();
        serving.join().unwrap();
    }
}

#[test]
fn zit_a_branch_switch_is_caught_up_before_the_answer() {
    let tree = temp_tree("freshness-branch-switch");
    let root = tree.root.join("repo");
    repository(&root);
    git(&root, &["branch", "-M", "main"]);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    assert!(build_project_index(&root, &db, &options(&vcs), Duration::ZERO, &mut |_| {}, None).unwrap().success);
    assert_eq!(freshness_snapshot(&db).1, 1);
    git(&root, &["checkout", "-q", "-b", "b"]);
    write(&root, "a.rs", "pub fn branch_a() {}\n");
    write(&root, "d.rs", "pub fn branch_d() {}\n");
    git(&root, &["rm", "-q", "b.rs"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "branch changes"]);
    let head = git(&root, &["rev-parse", "HEAD"]);
    git(&root, &["checkout", "-q", "main"]);
    git(&root, &["checkout", "-q", "b"]);

    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root_text = root.to_string_lossy().into_owned();
    assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
    assert!(jobs.ended_ok("catch-up", &root_text));
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    assert_eq!(store.write_count().unwrap(), 2);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    for (path, present, absent) in [("a.rs", Some("branch_a"), Some("old_a")), ("d.rs", Some("branch_d"), None), ("b.rs", None, Some("old_b"))] {
        let nodes = store.nodes_by_file(path).unwrap();
        if let Some(name) = present { assert!(nodes.iter().any(|node| node.name == name), "{path} missing {name}"); }
        if let Some(name) = absent { assert!(!nodes.iter().any(|node| node.name == name), "{path} still has {name}"); }
    }
    wire.close();
    serving.join().unwrap();
}

fn freshness_snapshot(db: &Path) -> (IndexCompletion, u64, u64, [Option<String>; 6]) {
    let store = Store::open_reader(db).unwrap();
    let snapshot = (
        store.completion().unwrap(),
        store.write_count().unwrap(),
        store.revision().unwrap(),
        [INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, ::index::INDEX_STATE_KEY, FOLD_IN_KEY, MODULE_CONFIG_METADATA_KEY, SCOPE_DIGEST_KEY]
            .map(|key| store.metadata(key).unwrap()),
    );
    store.close().unwrap();
    snapshot
}

#[test]
fn zit_first_reads_on_a_current_index_leave_database_files_alone() {
    let cases: Vec<_> = ["excluded", "unexcluded", "untracked-notes", "indexed-dirty-source"]
        .into_iter().map(|name| (name, std::thread::spawn(move || {
            let tree = temp_tree(&format!("freshness-first-reads-{name}"));
            let root = tree.root.join("repo");
            repository(&root);
            if name != "excluded" {
                write(&root, ".git/info/exclude", "");
            }
            if name == "untracked-notes" {
                write(&root, "notes.txt", "untracked notes\n");
            }
            if name == "indexed-dirty-source" {
                write(&root, "a.rs", "pub fn edited_before_build() {}\n");
            }
            let vcs = GitVcs::default();
            let db = database_path(&root);
            let opts = IndexOptions { git: Some(&vcs), ..IndexOptions::default() };
            // The data folder as the server makes it, with its own `.gitignore`.
            ::store::location::create_directory(&root).unwrap();
            assert!(build_project_index(&root, &db, &opts, Duration::ZERO, &mut |_| {}, None).unwrap().success, "{name}");
            if name != "excluded" {
                let status = git(&root, &["status", "--porcelain", "--untracked-files=all"]);
                assert!(!status.lines().any(|line| line.contains(&format!("{DEFAULT_INDEX_DIR}/"))), "{name}: {status}");
            }
            if name == "indexed-dirty-source" {
                let status = git(&root, &["status", "--porcelain", "--untracked-files=all"]);
                // The `git` helper trims its output, so the first line's leading status column may be gone.
                assert!(status.lines().any(|line| line.trim_start() == "M a.rs"), "{name}: {status}");
                let reader = Store::open_reader(&db).unwrap();
                assert!(!reader.nodes_by_name("edited_before_build").unwrap().is_empty(), "{name}: dirty content not indexed");
                reader.close().unwrap();
            }
            let before = freshness_snapshot(&db);
            assert_eq!(before.0, IndexCompletion::Complete, "{name}");
            assert!(before.3[5].is_some(), "{name}: cold build scope digest");
            let stamp = SearchWriter::open(&db).unwrap().stamped().unwrap();
            let data = root.join(DEFAULT_INDEX_DIR);
            let snapshot = |path: &Path| {
                let bytes = match std::fs::read(path) {
                    Ok(bytes) => bytes,
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                    Err(error) => panic!("{}: {error}", path.display()),
                };
                let mtime = if bytes.is_empty() { None } else { Some(std::fs::metadata(path).unwrap().modified().unwrap()) };
                (bytes, mtime)
            };
            let db_paths = [data.join(DATABASE_FILENAME), search_index_file_path(&data.join(DATABASE_FILENAME))];
            let wal_paths = db_paths.each_ref().map(|path| {
                let mut wal = path.clone().into_os_string();
                wal.push("-wal");
                std::path::PathBuf::from(wal)
            });
            let wal_before = wal_paths.each_ref().map(|path| snapshot(path));
            let names = || std::fs::read_dir(&data).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect::<std::collections::BTreeSet<_>>();
            let names_before = names();
            let db_before = db_paths.each_ref().map(|path| snapshot(path));

            let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
            let root_text = root.to_string_lossy().into_owned();
            assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready", "{name}");
            assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true, "{name}");
            assert!(jobs.ended_ok("catch-up", &root_text), "{name}: {:?}", jobs.all());
            for (path, before) in wal_paths.iter().zip(wal_before) {
                let after = snapshot(path);
                assert_eq!(after.0.len(), before.0.len(), "{name}: WAL length {}", path.display());
                assert_eq!(after.0, before.0, "{name}: WAL content {}", path.display());
                assert_eq!(after.1, before.1, "{name}: WAL mtime {}", path.display());
            }
            // Database files only: `writer.pid` is rewritten by host-lock's `mark_writer_ready` on each catch-up.
            for new in names().difference(&names_before).filter(|new| new.contains(".db")) {
                // An empty WAL and its index (`-shm`, never zero bytes once open) beside a database already there.
                let beside = |suffix: &str| new.strip_suffix(suffix).is_some_and(|db| names_before.contains(db));
                let empty_pair = beside("-shm") || (beside("-wal") && std::fs::metadata(data.join(new)).unwrap().len() == 0);
                assert!(empty_pair, "{name}: new file {new} in the data folder");
            }
            for (path, before) in db_paths.iter().zip(db_before) {
                let after = snapshot(path);
                assert!(after.0 == before.0, "{name}: database bytes {}", path.display());
                assert_eq!(after.1, before.1, "{name}: database mtime {}", path.display());
            }
            wire.close();
            serving.join().unwrap();
            assert_eq!(freshness_snapshot(&db), before, "{name}: completion, count, revision and metadata");
            assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), stamp, "{name}: sidecar stamp");
            eprintln!("{name}: PASS");
        }))).collect();
    let failed: Vec<_> = cases.into_iter().filter_map(|(name, case)| case.join().err().map(|_| name)).collect();
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_a_catch_up_after_a_commit_that_changes_no_file_records_the_head_without_a_job() {
    let tree = temp_tree("freshness-catch-up-empty-commit");
    let root = tree.root.join("repo");
    repository(&root);
    let vcs = GitVcs::default();
    let db = database_path(&root);
    let opts = IndexOptions { git: Some(&vcs), ..IndexOptions::default() };
    assert!(build_project_index(&root, &db, &opts, Duration::ZERO, &mut |_| {}, None).unwrap().success);
    let before = freshness_snapshot(&db);
    assert_eq!(before.0, IndexCompletion::Complete);
    git(&root, &["commit", "-q", "--allow-empty", "-m", "empty"]);
    let new_head = git(&root, &["rev-parse", "HEAD"]);

    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let root_text = root.to_string_lossy().into_owned();
    assert_eq!(wire.request("ensure", json!({ "projectPath": root_text }))["result"]["kind"], "ready");
    assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
    assert!(jobs.ended_ok("catch-up", &root_text));
    wire.close();
    serving.join().unwrap();

    let after = freshness_snapshot(&db);
    assert_eq!(after.0, IndexCompletion::Complete);
    assert_eq!(after.1, before.1, "write count");
    assert_ne!(after.2, before.2, "revision");
    assert_eq!(after.3[0].as_deref(), Some(new_head.as_str()));
    assert!(after.3[3].as_deref().unwrap_or_default().is_empty());
    assert_eq!(after.3[2], before.3[2], "index state");
    assert_eq!(after.3[4], before.3[4], "module config");
    let store = Store::open_reader(&db).unwrap();
    assert_eq!(::index::indexed_dirty_paths(&store, &new_head).unwrap(), Some(Vec::new()));
    store.close().unwrap();
}

// codechi:test rit
//! Catch-up keeps a folded or seeded worktree's search sidecar without a whole-corpus rebuild.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::builder::seed::seed_from_sibling;
use ::index::index_repo_with_memory;
use ::index::overlay::{fold_in, sync_base};
use ::index::project_index::open_hold_search;
use ::index::{index_repo, sync_repo, IndexOptions, IndexPhase, IndexProgress, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::search::search::corpus::{search_sidecar_path, SearchReader, SearchWriter};
use ::store::location::DEFAULT_INDEX_DIR;
use ::store::{location::database_path, IndexCompletion, Store};
use serde_json::json;

use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

fn committed_repo(root: &Path) {
    for (path, body) in [
        ("edit.rs", "pub fn edit() {}\n"),
        ("one.rs", "pub fn one() {}\n"),
        ("two.rs", "pub fn two() {}\n"),
        ("three.rs", "pub fn three() {}\n"),
    ] {
        write(root, path, body);
    }
    git(root, &["init", "-q"]);
    write(root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "fixture"]);
}

fn indexed_repo(root: &Path) {
    committed_repo(root);
    let head = git(root, &["rev-parse", "HEAD"]);
    let vcs = GitVcs::default();
    let store = Store::open_writer(&database_path(root)).unwrap();
    let options = IndexOptions { git: Some(&vcs), resolve: false, ..IndexOptions::default() };
    assert!(index_repo(root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
    let (writer, warning) = open_hold_search(&store, &database_path(root));
    assert!(warning.is_none(), "{warning:?}");
    assert_eq!(writer.unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
    store.close().unwrap();
}

fn interrupt_after_first_write(p: &IndexProgress) {
    if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
        std::panic::resume_unwind(Box::new("interrupt after the first row write"));
    }
}

fn checked_search_ids(store: &Store, db: &Path, token: &str) -> Vec<String> {
    let (writer, warning) = open_hold_search(store, db);
    assert!(warning.is_none(), "{warning:?}");
    assert!(writer.is_some());
    SearchReader::open(db).unwrap().map(|mut reader| {
        reader.phrase_matches(&[token.to_string()], false).unwrap().ids
    }).unwrap_or_default()
}

fn base_files(root: &Path) -> Vec<String> {
    let db = database_path(root);
    let stem = search_sidecar_path(&db).file_stem().unwrap().to_string_lossy().into_owned();
    let prefix = format!("{stem}-base-");
    let mut files: Vec<_> = std::fs::read_dir(db.parent().unwrap()).unwrap().map(|entry| {
        entry.unwrap().file_name().to_string_lossy().into_owned()
    }).filter(|name| name.starts_with(&prefix) && name.ends_with(".db")).collect();
    files.sort();
    files
}

struct FinishObserver {
    db: PathBuf,
    last: Mutex<Option<(Option<u64>, IndexCompletion)>>,
}

impl Vcs for FinishObserver {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        GitVcs::default().revision(dir)
    }
    fn changed_between(&self, dir: &Path, from: &Revision, to: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        GitVcs::default().changed_between(dir, from, to)
    }
    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        let stamp = SearchWriter::open(&self.db).unwrap().stamped().unwrap();
        let completion = Store::open_reader(&self.db).unwrap().completion().unwrap();
        *self.last.lock().unwrap() = Some((stamp, completion));
        GitVcs::default().dirty_paths(dir)
    }
    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        GitVcs::default().files(dir)
    }
    fn is_ignored(&self, dir: &Path, path: &Path) -> Result<bool, VcsError> {
        GitVcs::default().is_ignored(dir, path)
    }
    fn ignored_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().ignored_folders(dir)
    }
    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        GitVcs::default().ignore_rule_files(dir)
    }
    fn nested_repositories(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().nested_repositories(dir)
    }
    fn untracked_folders(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        GitVcs::default().untracked_folders(dir)
    }
    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        GitVcs::default().shared_store(dir)
    }
    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        GitVcs::default().sibling_working_copies(dir)
    }
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        GitVcs::default().working_copy_root(dir)
    }
    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        GitVcs::default().revision_distance(dir, a, b)
    }
}

#[test]
fn zit_a_resumed_folds_search_stamp_is_taken_before_its_finish() {
    let tree = temp_tree("sidecar-fold-resumed");
    let root = tree.root.join("repo");
    indexed_repo(&root);
    write(&root, "edit.rs", "pub fn edited() {}\n");
    git(&root, &["commit", "-q", "-am", "edit"]);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, files_per_batch: 1, ..IndexOptions::default() };
    // A cancelled sync still sends its written rows; unwind at the first write to model a stopped process before that batch.
    let mut progress = interrupt_after_first_write;
    let mut search = Some(SearchWriter::open(&db).unwrap());
    let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        fold_in(&root, &store, &vcs, &options, &mut search, &mut progress, None)
    }));
    assert!(interrupted.is_err(), "the first row was not written");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    drop(search);
    let mut search = Some(SearchWriter::open(&db).unwrap());
    assert_ne!(search.as_mut().unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()), "interrupted sidecar must lag");
    let observer = FinishObserver { db: db.clone(), last: Mutex::new(None) };
    let resumed = fold_in(&root, &store, &observer, &options, &mut search, &mut |_| {}, None).unwrap().unwrap();
    assert!(resumed.success && !resumed.cancelled, "{resumed:?}");
    let content = store.content_revision().unwrap();
    let (stamp, completion) = observer.last.lock().unwrap().take().unwrap();
    assert_eq!(completion, IndexCompletion::Incomplete, "finish has not written yet");
    assert_eq!(stamp, Some(content), "the sidecar must be stamped before the finish; resumed={resumed:?}");
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(content));
    drop(search);
    assert!(!checked_search_ids(&store, &db, "edited").is_empty());
}

#[test]
fn zit_a_resumed_whole_tree_syncs_rows_are_searchable_after_it_finishes() {
    let tree = temp_tree("sidecar-sync-resumed");
    let root = tree.root.join("repo");
    indexed_repo(&root);
    write(&root, "edit.rs", "pub fn edited() {}\n");
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, files_per_batch: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        sync_repo(&root, &store, &options, &mut search, &mut interrupt_after_first_write, None)
    }));
    assert!(interrupted.is_err());
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    drop(search);
    let mut search = SearchWriter::open(&db).unwrap();
    let resumed = sync_repo(&root, &store, &options, &mut search, &mut |_| {}, None).unwrap();
    assert!(resumed.success && !resumed.cancelled, "{resumed:?}");
    assert_eq!(search.stamped().unwrap(), Some(store.content_revision().unwrap()), "resumed sync stamp");
    drop(search);
    assert!(!checked_search_ids(&store, &db, "edited").is_empty());
}

#[test]
fn zit_a_resumed_cold_builds_rows_are_searchable_after_its_resume() {
    let tree = temp_tree("sidecar-build-resumed");
    let root = tree.root.join("repo");
    committed_repo(&root);
    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: false, threads: 1, files_per_batch: 1, ..IndexOptions::default() };
    let mut search = SearchWriter::open(&db).unwrap();
    let interrupted = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        store.with_cold_build(|store| {
            index_repo_with_memory(&root, store, &options, &mut search, &mut interrupt_after_first_write, None, 0)
        })
    }));
    assert!(interrupted.is_err());
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert!(!store.nodes_by_name("edit").unwrap().is_empty());
    drop(search);
    let mut search = SearchWriter::open(&db).unwrap();
    let resumed = sync_repo(&root, &store, &options, &mut search, &mut |_| {}, None).unwrap();
    assert!(resumed.success && !resumed.cancelled, "{resumed:?}");
    assert_eq!(search.stamped().unwrap(), Some(store.content_revision().unwrap()), "resumed cold build stamp");
    drop(search);
    assert!(!checked_search_ids(&store, &db, "edit").is_empty());
}

#[test]
fn zit_a_folded_one_file_catch_up_leaves_the_sidecar_stamped_and_a_reopen_does_not_rebuild() {
    let tree = temp_tree("sidecar-fold");
    let root = tree.root.join("repo");
    indexed_repo(&root);
    let before = base_files(&root);
    assert!(!before.is_empty());
    write(&root, "edit.rs", "pub fn edited() {}\n");
    // Committed, so HEAD moves and the catch-up folds the one landed file; at an unmoved HEAD it is the whole-tree sync.
    git(&root, &["commit", "-q", "-am", "edit"]);

    let db = database_path(&root);
    let store = Store::open_writer(&db).unwrap();
    let vcs = GitVcs::default();
    let options = IndexOptions { git: Some(&vcs), resolve: false, ..IndexOptions::default() };
    let (mut search, warning) = open_hold_search(&store, &db);
    assert!(warning.is_none(), "{warning:?}");
    let result = sync_base(&root, &store, &mut search, &vcs, &options, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(result.modified, ["edit.rs"]);
    assert!(result.added.is_empty() && result.removed.is_empty());
    assert_eq!(result.files_checked, 1);
    assert_eq!(result.extraction.files_discovered, 1);
    assert_eq!(base_files(&root), before, "catch-up rebuilt the sidecar");
    assert_eq!(search.as_mut().unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()), "fold stamp");

    drop(search);
    let (reopened, warning) = open_hold_search(&store, &db);
    assert!(warning.is_none(), "{warning:?}");
    assert!(reopened.is_some());
    assert_eq!(base_files(&root), before, "reopening rebuilt the sidecar");

    let builder_root = tree.root.join("builder-repo");
    indexed_repo(&builder_root);
    let builder_before = base_files(&builder_root);
    assert!(!builder_before.is_empty());
    write(&builder_root, "edit.rs", "pub fn edited() {}\n");
    let root_text = builder_root.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("ensure", json!({ "projectPath": root_text }));
    assert_eq!(reply["result"]["kind"], "ready", "{reply}");
    assert_eq!(wire.request("caughtUp", json!({ "root": root_text }))["ok"], true);
    assert!(jobs.wait_ended_ok("catch-up", root_text), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
    let builder_db = database_path(&builder_root);
    let builder_store = Store::open_reader(&builder_db).unwrap();
    assert!(!builder_store.nodes_by_name("edited").unwrap().is_empty());
    assert_eq!(base_files(&builder_root), builder_before, "builder catch-up rebuilt the sidecar");
    assert_eq!(
        SearchWriter::open(&builder_db).unwrap().stamped().unwrap(),
        Some(builder_store.content_revision().unwrap())
    );
}

#[test]
fn zit_a_seeded_worktrees_first_catch_up_does_not_rebuild_the_sidecar() {
    let tree = temp_tree("sidecar-seed");
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    indexed_repo(&source);
    let before = base_files(&source);
    assert!(!before.is_empty());
    git(&source, &["worktree", "add", "-q", "--detach", target.to_str().unwrap(), "HEAD"]);
    seed_from_sibling(&target, &source, None, None).unwrap();
    assert!(search_sidecar_path(&database_path(&target)).is_file(), "seed did not copy the sidecar");
    assert_eq!(base_files(&target), before, "seed did not copy the sidecar base");
    write(&target, "edit.rs", "pub fn edited() {}\n");

    let root = target.to_str().unwrap();
    let (mut wire, jobs, serving) = in_process(&tree.root.join("state"));
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"]["kind"], "ready", "{reply}");
    assert_eq!(wire.request("caughtUp", json!({ "root": root }))["ok"], true);
    assert!(jobs.wait_ended_ok("catch-up", root), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();

    let db = database_path(&target);
    let store = Store::open_reader(&db).unwrap();
    assert!(!store.nodes_by_name("edited").unwrap().is_empty());
    assert_eq!(base_files(&target), before, "first catch-up rebuilt the sidecar");
    assert_eq!(SearchWriter::open(&db).unwrap().stamped().unwrap(), Some(store.content_revision().unwrap()));
}

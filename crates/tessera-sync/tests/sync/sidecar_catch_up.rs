//! Catch-up keeps a folded or seeded worktree's search sidecar without a whole-corpus rebuild.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::builder_seed::seed_from_sibling;
use ::index_overlay::{fold_in, sync_base};
use ::index_project::open_hold_search;
use ::index_build::index_repo;
use ::index_engine::sync_repo;
use ::index_types::IndexOptions;
use index_data::{IndexPhase, IndexProgress};
use ::index_search::NoSearchSink;
use ::index_git::INDEXED_AT_COMMIT_KEY;
use ::repo_state_git::{ChangedPath, GitVcs, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::search_sidecar::search_sidecar_path;
use ::search_reader::SearchReader;
use ::search_writer::SearchWriter;
use ::store_location::DEFAULT_INDEX_DIR;
use ::store_location::database_path;
use ::store_types::IndexCompletion;
use ::store_handle::Store;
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

mod resume;
mod stamp;

pub(crate) fn seeded(cases: &mut crate::Cases) {
    stamp::seeded(cases);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    resume::cases(cases);
    stamp::cases(cases);
}

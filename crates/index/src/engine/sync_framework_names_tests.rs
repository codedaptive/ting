// codechi:test rit
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use super::engine_test_support::{built, hand_store, put};
use super::sync_framework_names::sync_framework_names;
use super::sync_framework_names_with::sync_framework_names_with;
use super::sync_frameworks::SyncFrameworks::{self, Detected, NotDetected, Recorded};
use super::sync_run::SyncRun;
use crate::{IndexOptions, FRAMEWORKS_AT_INDEX_KEY};
use ::repo_state::git::{ChangedPath, Revision, SiblingWorkingCopy, VcsError, WorkingCopyFiles};
use ::shared::git::Vcs;
use ::store::{Store, StoreError};

const VAPOR: &str = "import Vapor\n";
const PLAIN: &str = "struct Plain {}\n";

fn names(
    root: &Path,
    store: &Store,
    cancel: Option<&AtomicBool>,
    scanned: Option<Vec<String>>,
    added: &[String],
    extracting: bool,
) -> SyncFrameworks {
    let options = IndexOptions::default();
    let run = SyncRun { root, store, options: &options, indexed_at: 2, cancel, started: Instant::now() };
    sync_framework_names(&run, scanned, added, extracting).unwrap()
}

pub(super) struct TopNotRead;

impl Vcs for TopNotRead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Failed("denied".into())) }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { Err(VcsError::Unavailable) }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { Err(VcsError::Unavailable) }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { Err(VcsError::Unavailable) }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { Err(VcsError::Unavailable) }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { Err(VcsError::Unavailable) }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { Err(VcsError::Unavailable) }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

#[test]
fn rit_sync_framework_names_requires_recorded_names_when_the_top_is_unread() {
    for (row, metadata, expected) in [
        ("sync-frameworks-recorded", Some(r#"["react"]"#), Some(Recorded(vec!["react".to_string()]))),
        ("sync-frameworks-missing", None, None),
    ] {
        let (root, store) = hand_store(row, &[], &[]);
        if let Some(value) = metadata {
            store.set_metadata(FRAMEWORKS_AT_INDEX_KEY, value, 1).unwrap();
        }
        let run = SyncRun {
            root: &root,
            store: &store,
            options: &IndexOptions::default(),
            indexed_at: 2,
            cancel: None,
            started: Instant::now(),
        };
        let answer = sync_framework_names_with(&TopNotRead, &run, None, &["app.js".to_string()], true);
        match expected {
            Some(names) => assert_eq!(answer.unwrap(), names, "{row}"),
            None => assert!(matches!(answer, Err(StoreError::Unreadable { .. })), "{row}: {answer:?}"),
        }
    }
}

#[test]
fn rit_a_named_sync_detects_from_a_stored_file() {
    let (root, store) = built("sync-frameworks-stored", &[("Sources/App.swift", VAPOR)]);
    assert_eq!(names(&root, &store, None, None, &[], true), Detected(vec!["vapor".to_string()]));
}

#[test]
fn rit_a_named_sync_detects_from_an_added_file() {
    let (root, store) = built("sync-frameworks-added", &[("Sources/Old.swift", PLAIN)]);
    put(&root, "Sources/New.swift", VAPOR);
    let added = ["Sources/New.swift".to_string()];
    assert_eq!(names(&root, &store, None, None, &added, true), Detected(vec!["vapor".to_string()]));
}

#[test]
fn rit_a_whole_tree_sync_detects_from_the_scanned_paths() {
    let (root, store) = built("sync-frameworks-scanned", &[("Sources/Old.swift", PLAIN)]);
    put(&root, "Sources/Other.swift", VAPOR);
    let scanned = Some(vec!["Sources/Other.swift".to_string()]);
    assert_eq!(names(&root, &store, None, scanned, &[], true), Detected(vec!["vapor".to_string()]));
}

#[test]
fn rit_a_file_in_no_list_is_not_read() {
    let (root, store) = built("sync-frameworks-unlisted", &[("Sources/Old.swift", PLAIN)]);
    put(&root, "Sources/Stray.swift", VAPOR);
    assert_eq!(names(&root, &store, None, None, &[], true), Detected(Vec::new()));
}

#[test]
fn a_cancelled_sync_detects_nothing() {
    let (root, store) = built("sync-frameworks-cancelled", &[("Sources/App.swift", VAPOR)]);
    let cancel = AtomicBool::new(true);
    assert_eq!(names(&root, &store, Some(&cancel), None, &[], true), NotDetected);
}

#[test]
fn a_sync_extracting_nothing_detects_nothing() {
    let (root, store) = built("sync-frameworks-idle", &[("Sources/App.swift", VAPOR)]);
    assert_eq!(names(&root, &store, None, None, &[], false), NotDetected);
}

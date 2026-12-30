// codechi:test rit
use super::{read_checkpoint, AnswerCheckpoint, Dirty};
use ::repo_state::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::ccvcslib::{PathContent, UncommittedPath};
use std::cell::RefCell;
use std::path::{Path, PathBuf};

struct FakeVcs {
    revision: Result<Revision, VcsError>,
    dirty: Result<Vec<UncommittedPath>, VcsError>,
    calls: RefCell<Vec<(&'static str, PathBuf)>>,
}

impl Vcs for FakeVcs {
    fn revision(&self, root: &Path) -> Result<Revision, VcsError> {
        self.calls.borrow_mut().push(("revision", root.into()));
        self.revision.clone()
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn uncommitted_paths(&self, root: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        self.calls.borrow_mut().push(("uncommitted_paths", root.into()));
        self.dirty.clone()
    }
    fn changed_between(
        &self,
        _: &Path,
        _: &Revision,
        _: &Revision,
    ) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

fn fake(
    revision: Result<Revision, VcsError>,
    dirty: Result<Vec<UncommittedPath>, VcsError>,
) -> FakeVcs {
    FakeVcs {
        revision,
        dirty,
        calls: RefCell::new(vec![]),
    }
}

#[test]
fn zut_trims_head_hashes_dirty_and_passes_root_to_revision_and_uncommitted_paths() {
    let vcs = fake(
        Ok(Revision("  abc123 \n".into())),
        Ok(vec![UncommittedPath {
            path: b"subdir/file.rs".to_vec(),
            content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        }]),
    );
    let root = Path::new("/project/subdir");
    // Input: subdir/file.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
    assert_eq!(
        read_checkpoint(root, &vcs, || Some(2)),
        AnswerCheckpoint {
            head: Some("abc123".into()),
            dirty: Dirty::Hash(
                "a27117fc13be4e03b11435907b8c6c50e90cb7454b89b8758eee2d1245f793a7".into()
            ),
            pending: Some(2),
            fresh: false,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
    let calls = vcs.calls.borrow();
    assert_eq!(calls.len(), 2);
    assert!(calls.contains(&("revision", root.into())));
    assert!(calls.contains(&("uncommitted_paths", root.into())));
}

#[test]
fn empty_head_and_clean_paths_with_zero_pending_are_fresh() {
    let vcs = fake(Ok(Revision("  ".into())), Ok(vec![]));
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || Some(0)),
        AnswerCheckpoint {
            head: None,
            dirty: Dirty::None,
            pending: Some(0),
            fresh: true,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
}

#[test]
fn vcs_failures_and_unknown_pending_default_to_none_and_not_fresh() {
    let vcs = fake(Err(VcsError::Unavailable), Err(VcsError::Unavailable));
    assert_eq!(
        read_checkpoint(Path::new("/project"), &vcs, || None),
        AnswerCheckpoint {
            head: None,
            dirty: Dirty::None,
            pending: None,
            fresh: false,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        }
    );
}

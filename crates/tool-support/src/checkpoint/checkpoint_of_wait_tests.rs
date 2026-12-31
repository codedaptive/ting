// codechi:test zit
use super::{checkpoint_of_wait, format_checkpoint_text, AnswerCheckpoint, Dirty, FreshWait};
use ::repo_state::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::ccvcslib::{PathContent, UncommittedPath};
use std::path::{Path, PathBuf};

struct FakeVcs;

impl Vcs for FakeVcs {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision(" abc123 \n".into()))
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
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
    fn uncommitted_paths(&self, _: &Path) -> Result<Vec<UncommittedPath>, VcsError> {
        Ok(vec![UncommittedPath {
            path: b"changed.rs".to_vec(),
            content: PathContent::Id("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".into()),
        }])
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

#[test]
fn carries_wait_fields_and_reads_head_and_dirty() {
    let wait = FreshWait {
        pending: Some(3),
        waited_ms: 27,
        timed_out: true,
        sync_error: Some("boom".into()),
    };
    assert_eq!(
        checkpoint_of_wait(Path::new("/project"), &FakeVcs, wait),
        AnswerCheckpoint {
            // dirty input: changed.rs\0aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n
            head: Some("abc123".into()),
            dirty: Dirty::Hash(
                "f6ff0a4c3e28fe57cbd7c938feb5d869ffd604511b22faa1f356a2fa89dd19e6".into()
            ),
            pending: Some(3),
            fresh: false,
            waited_ms: 27,
            timed_out: true,
            sync_error: Some("boom".into()),
        }
    );
}

#[test]
fn freshness_requires_measured_zero() {
    for (pending, fresh) in [(Some(0), true), (Some(1), false), (None, false)] {
        let wait = FreshWait {
            pending,
            waited_ms: 0,
            timed_out: false,
            sync_error: None,
        };
        let checkpoint = checkpoint_of_wait(Path::new("/project"), &FakeVcs, wait);
        assert_eq!(checkpoint.fresh, fresh);
    }
}

#[test]
fn sync_error_wait_formats_the_read_only_note() {
    let wait = FreshWait {
        pending: Some(3),
        waited_ms: 7,
        timed_out: false,
        sync_error: Some("this session holds the index read-only".into()),
    };
    let checkpoint = checkpoint_of_wait(Path::new("/project"), &FakeVcs, wait);
    assert!(format_checkpoint_text(&checkpoint).ends_with("Note: the index could not be synced (this session holds the index read-only); 3 files are pending, and this answer may not reflect them."));
}

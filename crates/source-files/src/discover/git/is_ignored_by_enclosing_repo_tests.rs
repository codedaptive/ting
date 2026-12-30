// codechi:test zut
use std::path::{Path, PathBuf};

use crate::discover::is_ignored_by_enclosing_repo;
use ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

/// A `Vcs` that knows no repository but answers every `is_ignored` question yes.
struct IgnoresEverything;

impl Vcs for IgnoresEverything {
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Ok(true)
    }
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> {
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

#[test]
fn is_ignored_by_enclosing_repo_asks_the_vcs_it_is_given() {
    let absent = std::env::temp_dir().join(format!("tessera-enclosing-absent-{}", std::process::id()));
    assert!(is_ignored_by_enclosing_repo(&IgnoresEverything, &absent));
}

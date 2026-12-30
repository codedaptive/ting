use std::cell::RefCell;
use std::path::{Path, PathBuf};
use vcs::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

pub(super) struct FakeVcs {
    pub calls: RefCell<Vec<(PathBuf, String, String)>>,
    pub answer: Result<Option<String>, VcsError>,
}

impl Vcs for FakeVcs {
    fn file_at_revision(&self, dir: &Path, revision: &Revision, path: &str) -> Result<Option<String>, VcsError> {
        self.calls.borrow_mut().push((dir.to_path_buf(), revision.0.clone(), path.into()));
        match &self.answer {
            Ok(value) => Ok(value.clone()),
            Err(_) => Err(VcsError::Unavailable),
        }
    }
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
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Err(VcsError::Unavailable) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

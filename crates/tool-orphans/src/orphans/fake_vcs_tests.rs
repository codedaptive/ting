use std::cell::Cell;
use std::path::{Path, PathBuf};
use vcs::{ChangedPath, Changes, ChangesSince, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

pub(super) struct FakeVcs {
    pub exists: bool,
    pub ancestor: Option<String>,
    pub changes: Option<Changes>,
    pub dirty: bool,
    pub root_error: VcsError,
    pub root_calls: Cell<usize>,
}
impl Default for FakeVcs {
    fn default() -> Self {
        Self {
            exists: true,
            ancestor: Some("0123456789abcdef".into()),
            changes: Some(Changes { paths: vec![], patch: Some(String::new()) }),
            dirty: false,
            root_error: VcsError::NotAWorkingCopy,
            root_calls: Cell::new(0),
        }
    }
}
impl Vcs for FakeVcs {
    fn resolve_revision(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> { Ok(self.exists.then(|| Revision("base".into()))) }
    fn common_ancestor(&self, _: &Path, _: &str) -> Result<Option<Revision>, VcsError> { Ok(self.ancestor.clone().map(Revision)) }
    fn changes(&self, _: &Path, _: &ChangesSince) -> Result<Option<Changes>, VcsError> { Ok(self.changes.clone()) }
    fn tracked_changes(&self, _: &Path) -> Result<bool, VcsError> { Ok(self.dirty) }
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
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        self.root_calls.set(self.root_calls.get() + 1);
        Err(self.root_error.clone())
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { Err(VcsError::Unavailable) }
}

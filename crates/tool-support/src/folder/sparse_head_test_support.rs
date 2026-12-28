use std::path::{Path, PathBuf};

use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

pub(crate) struct SparseHead(pub PathBuf, pub Option<VcsError>);

impl Vcs for SparseHead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        match &self.1 {
            Some(VcsError::NotAWorkingCopy) => Err(VcsError::NotAWorkingCopy),
            Some(VcsError::Unavailable) => Err(VcsError::Unavailable),
            Some(VcsError::Failed(message)) => Err(VcsError::Failed(message.clone())),
            Some(_) => unreachable!(),
            None => Ok(self.0.clone()),
        }
    }

    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        if path.split('/').any(|part| part == "faulty") {
            return Err(VcsError::Unavailable);
        }
        Ok(path.split('/').any(|part| part == "left"))
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> { unimplemented!() }
    fn changed_between(&self, _: &Path, _: &Revision, _: &Revision) -> Result<Vec<ChangedPath>, VcsError> { unimplemented!() }
    fn dirty_paths(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn files(&self, _: &Path) -> Result<WorkingCopyFiles, VcsError> { unimplemented!() }
    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> { unimplemented!() }
    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> { unimplemented!() }
    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> { unimplemented!() }
    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

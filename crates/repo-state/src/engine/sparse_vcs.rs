use std::path::{Path, PathBuf};

use ::vcs::{ChangedPath, OwnRepository, Revision, SiblingWorkingCopy, TrackedEntry, Vcs, VcsError, WorkingCopyFiles};

pub(super) struct SparseVcs {
    pub top: PathBuf,
    pub leaves_out: fn(&Path, &str) -> Result<bool, VcsError>,
}

impl Vcs for SparseVcs {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Ok(self.top.clone())
    }

    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("0123456789abcdef".into()))
    }

    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> {
        Ok(if dir == self.top { OwnRepository::Embedded } else { OwnRepository::None })
    }

    fn sparse_leaves_out(&self, root: &Path, path: &str) -> Result<bool, VcsError> {
        (self.leaves_out)(root, path)
    }

    fn is_sparse(&self, _: &Path) -> Result<bool, VcsError> {
        Ok(true)
    }

    fn tracked_entries(&self, _: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        Ok(Vec::new())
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

    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignored_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignore_rule_files(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn nested_repositories(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn untracked_folders(&self, _: &Path) -> Result<Vec<String>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn shared_store(&self, _: &Path) -> Result<PathBuf, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn sibling_working_copies(&self, _: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

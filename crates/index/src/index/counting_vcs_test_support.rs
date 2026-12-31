use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use ::repo_state::git::{ChangedPath, ConfigSetting, GitVcs, OwnRepository, Revision, RevisionEntry, SiblingWorkingCopy, TrackedEntry, Vcs, VcsError, WorkingCopyFiles};

#[derive(Default)]
pub(super) struct CountingVcs {
    inner: GitVcs,
    pub(super) reads: AtomicUsize,
}

impl Vcs for CountingVcs {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> { self.inner.revision(dir) }
    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> { self.inner.working_copy_root(dir) }
    fn own_repository(&self, dir: &Path) -> Result<OwnRepository, VcsError> { self.inner.own_repository(dir) }
    fn is_sparse(&self, dir: &Path) -> Result<bool, VcsError> { self.inner.is_sparse(dir) }
    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> { self.inner.config_origin(dir, key) }
    fn sparse_leaves_out(&self, dir: &Path, path: &str) -> Result<bool, VcsError> { self.inner.sparse_leaves_out(dir, path) }
    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> { self.inner.tracked_entries(dir) }
    fn files_at_revision(&self, dir: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> { self.inner.files_at_revision(dir, revision) }
    fn stored_contents_up_to(&self, dir: &Path, ids: &[String], limit: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        self.reads.fetch_add(1, Ordering::Relaxed);
        self.inner.stored_contents_up_to(dir, ids, limit)
    }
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

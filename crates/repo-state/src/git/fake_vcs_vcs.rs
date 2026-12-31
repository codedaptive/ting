use std::path::{Path, PathBuf};

use super::fake_vcs::FakeVcs;
use super::{IgnoreRuleFile, Lineage, Revision, SiblingWorkingCopy, Vcs, VcsError};
use ::vcs::{ChangedPath, ConfigSetting, RevisionEntry, TrackedEntry, WorkingCopyFiles};

fn record(fake: &FakeVcs, method: &'static str, dir: &Path) {
    fake.calls.borrow_mut().push((method, dir.to_path_buf()));
}

impl Vcs for FakeVcs {
    fn revision(&self, dir: &Path) -> Result<Revision, VcsError> {
        record(self, "revision", dir);
        (self.revision)(dir)
    }

    fn changed_between(
        &self,
        dir: &Path,
        from: &Revision,
        to: &Revision,
    ) -> Result<Vec<ChangedPath>, VcsError> {
        record(self, "changed_between", dir);
        (self.changed_between)(dir, from, to)
    }

    fn file_at_revision(
        &self,
        dir: &Path,
        revision: &Revision,
        path: &str,
    ) -> Result<Option<String>, VcsError> {
        record(self, "file_at_revision", dir);
        (self.file_at_revision)(dir, revision, path)
    }

    fn files_at_revision(
        &self,
        dir: &Path,
        revision: &Revision,
    ) -> Result<Vec<RevisionEntry>, VcsError> {
        record(self, "files_at_revision", dir);
        (self.files_at_revision)(dir, revision)
    }

    fn dirty_paths(&self, dir: &Path) -> Result<Vec<String>, VcsError> {
        record(self, "dirty_paths", dir);
        (self.dirty_paths)(dir)
    }

    fn files(&self, dir: &Path) -> Result<WorkingCopyFiles, VcsError> {
        record(self, "files", dir);
        (self.files)(dir)
    }

    fn tracked_entries(&self, dir: &Path) -> Result<Vec<TrackedEntry>, VcsError> {
        record(self, "tracked_entries", dir);
        (self.tracked_entries)(dir)
    }

    fn is_ignored(&self, dir: &Path, _: &Path) -> Result<bool, VcsError> {
        record(self, "is_ignored", dir);
        Err(VcsError::Unavailable)
    }

    fn ignored_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        record(self, "ignored_folders", dir);
        Err(VcsError::Unavailable)
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        record(self, "ignore_rule_files", dir);
        (self.ignore_rule_files)(dir)
    }

    fn ignore_rule_files_by_role(&self, dir: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        record(self, "ignore_rule_files_by_role", dir);
        (self.ignore_rule_files_by_role)(dir)
    }

    fn nested_repositories(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        record(self, "nested_repositories", dir);
        Err(VcsError::Unavailable)
    }

    fn untracked_folders(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        record(self, "untracked_folders", dir);
        Err(VcsError::Unavailable)
    }

    fn shared_store(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        record(self, "shared_store", dir);
        (self.shared_store)(dir)
    }

    fn sibling_working_copies(&self, dir: &Path) -> Result<Vec<SiblingWorkingCopy>, VcsError> {
        record(self, "sibling_working_copies", dir);
        (self.sibling_working_copies)(dir)
    }

    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        record(self, "working_copy_root", dir);
        (self.working_copy_root)(dir)
    }

    fn is_sparse(&self, dir: &Path) -> Result<bool, VcsError> {
        record(self, "is_sparse", dir);
        (self.is_sparse)(dir)
    }

    fn sparse_leaves_out(&self, dir: &Path, path: &str) -> Result<bool, VcsError> {
        record(self, "sparse_leaves_out", dir);
        (self.sparse_leaves_out)(dir, path)
    }

    fn revision_distance(&self, dir: &Path, a: &Revision, b: &Revision) -> Result<u64, VcsError> {
        record(self, "revision_distance", dir);
        (self.revision_distance)(dir, a, b)
    }

    fn lineage(&self, dir: &Path) -> Result<Lineage, VcsError> {
        record(self, "lineage", dir);
        (self.lineage)(dir)
    }

    fn config_origin(&self, dir: &Path, key: &str) -> Result<Option<ConfigSetting>, VcsError> {
        record(self, "config_origin", dir);
        (self.config_origin)(dir, key)
    }
}

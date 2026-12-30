use std::path::{Path, PathBuf};

use ::vcs::TreeEntry;

use super::revision_vcs::RevisionVcs;
use crate::{ChangedPath, IgnoreRuleFile, Revision, RevisionEntry, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};

impl Vcs for RevisionVcs {
    fn files_at_revision(&self, _: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        (self.files_at_revision)(revision)
    }

    fn stored_contents_up_to(&self, _: &Path, ids: &[String], max_bytes: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        (self.stored_contents_up_to)(ids, max_bytes)
    }

    fn stored_contents(&self, _: &Path, ids: &[String]) -> Result<Vec<Vec<u8>>, VcsError> {
        (self.stored_contents_up_to)(ids, u64::MAX)
    }

    fn file_bytes_at_revision(&self, _: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        (self.file_bytes_at_revision)(revision, path)
    }

    fn tree_entry(&self, _: &Path, tree: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        (self.tree_entry)(tree, path)
    }

    fn ref_value(&self, _: &Path, name: &str) -> Result<Option<Revision>, VcsError> {
        (self.ref_value)(name)
    }

    fn ignore_rule_files(&self, dir: &Path) -> Result<Vec<PathBuf>, VcsError> {
        (self.ignore_rule_files)(dir)
    }

    fn ignore_rule_files_by_role(&self, _: &Path) -> Result<Vec<IgnoreRuleFile>, VcsError> {
        Ok(vec![])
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

    fn is_ignored(&self, _: &Path, _: &Path) -> Result<bool, VcsError> {
        Err(VcsError::Unavailable)
    }

    fn ignored_folders(&self, _: &Path) -> Result<Vec<PathBuf>, VcsError> {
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

    fn working_copy_root(&self, dir: &Path) -> Result<PathBuf, VcsError> {
        Ok(dir.to_path_buf())
    }

    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> {
        Err(VcsError::Unavailable)
    }
}

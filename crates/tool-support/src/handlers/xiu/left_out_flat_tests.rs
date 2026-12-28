// codechi:test zut
use std::path::{Path, PathBuf};

use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::test_support::TempDir;
use super::left_out_flat::left_out_flat_with;

struct SparseHead(PathBuf);

impl Vcs for SparseHead {
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Ok(self.0.clone()) }
    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> { Ok(path.starts_with("left/")) }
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

#[test]
fn only_flat_sparse_folders_exclude_left_out_paths() {
    let dir = TempDir::new("left-out-flat");
    let vcs = SparseHead(dir.path.clone());
    let sparse = ::repo_state::root_prefix(&vcs, &dir.path);
    for (has_base, path, prefix, expected) in [
        (false, "left/b.rs", sparse.as_ref(), true),
        (false, "held/a.rs", sparse.as_ref(), false),
        (true, "left/b.rs", sparse.as_ref(), false),
        (false, "left/b.rs", None, false),
    ] {
        assert_eq!(
            left_out_flat_with(&vcs, has_base, prefix, path),
            expected,
            "{path}: has_base={has_base}, prefix={prefix:?}"
        );
    }
}

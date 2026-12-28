// codechi:test zut
use super::flat_sparse_drops;
use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use std::path::{Path, PathBuf};

struct Sparse(Result<bool, VcsError>);

impl Vcs for Sparse {
    fn is_sparse(&self, _: &Path) -> Result<bool, VcsError> {
        match &self.0 {
            Ok(sparse) => Ok(*sparse),
            Err(VcsError::NotAWorkingCopy) => Err(VcsError::NotAWorkingCopy),
            Err(VcsError::Unavailable) => Err(VcsError::Unavailable),
            Err(VcsError::Failed(message)) => Err(VcsError::Failed(message.clone())),
            Err(_) => unreachable!(),
        }
    }

    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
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
fn flat_sparse_drops_answers_from_is_sparse() {
    for (label, answer, expected) in [
        ("sparse", Ok(true), true),
        ("not sparse", Ok(false), false),
        ("not a working copy", Err(VcsError::NotAWorkingCopy), false),
        ("unavailable", Err(VcsError::Unavailable), true),
        ("failed", Err(VcsError::Failed("x".into())), true),
    ] {
        assert_eq!(flat_sparse_drops(&Sparse(answer), Path::new("/repo")), expected, "{label}");
    }
}

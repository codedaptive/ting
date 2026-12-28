// codechi:test zut
use std::path::{Path, PathBuf};

use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::git::canonical_path;
use ::shared::test_support::TempDir;

use super::sparse_hold_of;
use super::SparseHold::{Held, LeftOut, Unknown};

struct SparseHead(PathBuf, Option<VcsError>);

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
        if path.starts_with("sub/faulty/") {
            return Err(VcsError::Unavailable);
        }
        if path.starts_with("sub/left/") {
            return Ok(true);
        }
        assert_eq!(path, "sub/held/a.rs");
        Ok(false)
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

#[test]
fn sparse_hold_distinguishes_omitted_paths_from_unknown_membership() {
    let dir = TempDir::new("sparse-hold");
    let root = dir.join("sub");
    std::fs::create_dir_all(&root).unwrap();
    let top = &dir.path;
    for (name, wc, error, path, expected) in [
        ("held", top, None, "held/a.rs", Held),
        ("left out", &root.join(".."), None, "left/a.rs", LeftOut(canonical_path(top))),
        ("faulty", top, None, "faulty/a.rs", Unknown),
        ("plain folder", top, Some(VcsError::NotAWorkingCopy), "left/a.rs", Held),
        ("unavailable", top, Some(VcsError::Unavailable), "held/a.rs", Unknown),
        ("failed", top, Some(VcsError::Failed("denied".into())), "held/a.rs", Unknown),
        ("absolute", top, None, root.to_str().unwrap(), Held),
        ("outside top", &dir.join("other"), None, "left/a.rs", Held),
    ] {
        let vcs = SparseHead(wc.clone(), error);
        assert_eq!(sparse_hold_of(&vcs, &root, path), expected, "{name}");
    }
}

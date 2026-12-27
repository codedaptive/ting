// codechi:test zut
use std::path::{Path, PathBuf};

use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::test_support::TempDir;

use super::view_file_bytes::view_file_bytes_with;

struct SparseHead(PathBuf);

impl Vcs for SparseHead {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("tip".into()))
    }

    fn file_bytes_at_revision(&self, _: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!(revision.0, "tip");
        Ok((path != "left/gone.rs").then(|| b"head".to_vec()))
    }

    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        Ok(path.starts_with("sub/left/"))
    }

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
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { Ok(self.0.clone()) }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn a_left_out_path_of_a_layered_folder_is_read_from_head_and_any_other_from_disk() {
    let dir = TempDir::new("view-file-bytes");
    let root = dir.join("sub");
    for folder in ["left", "held"] {
        std::fs::create_dir_all(root.join(folder)).unwrap();
    }
    for path in ["left/a.rs", "left/gone.rs", "held/a.rs"] {
        std::fs::write(root.join(path), "disk").unwrap();
    }
    let vcs = SparseHead(dir.path.clone());
    for (case, layered, path, expected) in [
        ("layered, left out", true, "left/a.rs", Some("head")),
        ("layered, held", true, "held/a.rs", Some("disk")),
        ("not layered, left out", false, "left/a.rs", Some("disk")),
        ("layered, left out, missing at HEAD", true, "left/gone.rs", None),
    ] {
        assert_eq!(
            view_file_bytes_with(&vcs, &root, layered, path).as_deref(),
            expected.map(str::as_bytes),
            "{case}"
        );
    }
}

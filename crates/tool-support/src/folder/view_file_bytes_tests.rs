// codechi:test zut
use std::path::{Path, PathBuf};

use ::ccvcslib::{
    ChangedPath, Revision, RevisionEntry, RevisionEntryKind, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles,
};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};

use super::view_file_bytes::view_file_bytes_with;

struct SparseHead(PathBuf, Option<VcsError>);

impl Vcs for SparseHead {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("tip".into()))
    }

    fn files_at_revision(&self, _: &Path, revision: &Revision) -> Result<Vec<RevisionEntry>, VcsError> {
        assert_eq!(revision.0, "tip");
        Ok(vec![RevisionEntry::new(RevisionEntryKind::File, "head-blob", "sub/left/a.rs").with_size(Some(4))])
    }

    fn stored_contents_up_to(&self, _: &Path, ids: &[String], _: u64) -> Result<Vec<Vec<u8>>, VcsError> {
        assert_eq!(ids, ["head-blob"]);
        Ok(vec![b"head".to_vec()])
    }

    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        if path.starts_with("sub/faulty/") {
            return Err(VcsError::Unavailable);
        }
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
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> {
        match &self.1 {
            Some(VcsError::NotAWorkingCopy) => Err(VcsError::NotAWorkingCopy),
            Some(VcsError::Unavailable) => Err(VcsError::Unavailable),
            Some(VcsError::Failed(message)) => Err(VcsError::Failed(message.clone())),
            Some(_) => unreachable!(),
            None => Ok(self.0.clone()),
        }
    }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn sparse_folders_read_held_files_from_memory_and_only_layered_folders_read_left_out_files_from_head() {
    let dir = TempDir::new("view-file-bytes");
    let root = dir.join("sub");
    std::fs::create_dir_all(&root).unwrap();
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("held/a.rs".into(), b"memory".to_vec()),
        ("left/a.rs".into(), b"wrong memory".to_vec()),
        ("left/gone.rs".into(), b"wrong memory".to_vec()),
        ("faulty/a.rs".into(), b"wrong memory".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(&root, &fixture, None, false);
    let vcs = SparseHead(dir.path.clone(), None);
    for (path, flat, expected) in [
        ("held/a.rs", true, Some("memory")),
        ("left/a.rs", true, None),
        ("left/gone.rs", true, None),
        ("faulty/a.rs", true, None),
        ("../escape.rs", true, None),
        ("left/a.rs", false, Some("head")),
        ("held/a.rs", false, Some("memory")),
    ] {
        assert_eq!(
            view_file_bytes_with(&vcs, &root, &files, flat, path).as_deref(),
            expected.map(str::as_bytes),
            "{path}: flat={flat}"
        );
    }
}

#[test]
fn working_copy_root_errors_only_fall_back_for_non_repositories() {
    let dir = TempDir::new("view-file-bytes-root-errors");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("held/a.rs".into(), b"memory".to_vec()));
    let files = MemoryFileSource::from_fixture(&dir.path, &fixture, None, false);
    for (error, expected) in [
        (VcsError::NotAWorkingCopy, Some("memory")),
        (VcsError::Unavailable, None),
        (VcsError::Failed("denied".into()), None),
    ] {
        let case = format!("{error:?}");
        let vcs = SparseHead(dir.path.clone(), Some(error));
        assert_eq!(view_file_bytes_with(&vcs, &dir.path, &files, true, "held/a.rs").as_deref(), expected.map(str::as_bytes), "{case}");
    }
}

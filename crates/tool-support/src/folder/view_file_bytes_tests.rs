// codechi:test zut
use std::path::{Path, PathBuf};

use ::ccvcslib::{ChangedPath, Revision, RevisionEntryKind, SiblingWorkingCopy, TreeEntry, Vcs, VcsError, WorkingCopyFiles};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};

use super::view_file_bytes::view_file_bytes_with;

struct SparseHead(PathBuf, Option<VcsError>);

impl Vcs for SparseHead {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("tip".into()))
    }

    fn file_bytes_at_revision(&self, _: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!(revision.0, "tip");
        Ok((path != "left/gone.rs").then(|| b"head".to_vec()))
    }

    fn stored_file_size(&self, _: &Path, revision: &Revision, path: &Path) -> Result<Option<u64>, VcsError> {
        assert_eq!(revision.0, "tip");
        Ok((path != Path::new("left/gone.rs")).then_some(4))
    }

    fn sparse_leaves_out(&self, _: &Path, path: &str) -> Result<bool, VcsError> {
        if path.starts_with("sub/faulty/") {
            return Err(VcsError::Unavailable);
        }
        Ok(path.starts_with("sub/left/"))
    }

    fn tree_entry(&self, _: &Path, _: &Revision, path: &Path) -> Result<Option<TreeEntry>, VcsError> {
        let kind = match path.to_str().unwrap() {
            "left/a.rs" => Some(RevisionEntryKind::File),
            "left" => Some(RevisionEntryKind::Folder),
            _ => None,
        };
        Ok(kind.map(|kind| TreeEntry { kind, id: Revision("blob".into()) }))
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
fn flat_sparse_folder_reads_held_files_from_memory_left_out_from_head_and_sparse_errors_as_none() {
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
    for (path, expected) in [
        ("held/a.rs", Some("memory")),
        ("left/a.rs", Some("head")),
        ("left/gone.rs", None),
        ("faulty/a.rs", None),
        ("../escape.rs", None),
    ] {
        assert_eq!(view_file_bytes_with(&vcs, &root, &files, path).as_deref(), expected.map(str::as_bytes), "{path}");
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
        assert_eq!(view_file_bytes_with(&vcs, &dir.path, &files, "held/a.rs").as_deref(), expected.map(str::as_bytes), "{case}");
    }
}

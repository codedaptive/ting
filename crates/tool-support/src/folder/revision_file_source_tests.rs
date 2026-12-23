// codechi:test zut
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use ::ccvcslib::{ChangedPath, Revision, SiblingWorkingCopy, Vcs, VcsError, WorkingCopyFiles};
use ::shared::{FileRequest, FileSource, FileSourceError};

use super::RevisionFileSource;

struct StoredFiles(Mutex<Vec<String>>);

impl Vcs for StoredFiles {
    fn revision(&self, _: &Path) -> Result<Revision, VcsError> {
        Ok(Revision("tip".into()))
    }

    fn file_bytes_at_revision(&self, root: &Path, revision: &Revision, path: &str) -> Result<Option<Vec<u8>>, VcsError> {
        assert_eq!(root, Path::new("/repo"));
        assert_eq!(revision.0, "tip");
        self.0.lock().unwrap().push(path.into());
        Ok((path == "bin/run").then(|| b"test".to_vec()))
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
    fn working_copy_root(&self, _: &Path) -> Result<PathBuf, VcsError> { unimplemented!() }
    fn revision_distance(&self, _: &Path, _: &Revision, _: &Revision) -> Result<u64, VcsError> { unimplemented!() }
}

#[test]
fn reads_relative_paths_at_revision_with_size_limit() {
    let vcs = StoredFiles(Mutex::default());
    let root = Path::new("/repo");
    let revision = vcs.revision(root).unwrap();
    let files = RevisionFileSource { vcs: &vcs, root, revision: Some(&revision) };
    for (path, size, limit, expected) in [
        ("/repo/bin/run", None, 4, Ok((4, Some(b"test".to_vec())))),
        ("/repo/bin/run", None, 3, Ok((4, None))),
        ("/repo/bin/run", Some(4), 3, Ok((4, None))),
        ("/repo/missing", None, 4, Err(FileSourceError::NotFound)),
        ("/other/bin/run", None, 4, Err(FileSourceError::NotFound)),
    ] {
        let request = FileRequest { path: path.into(), size };
        let read = files.read_files(&[request], limit).pop().unwrap();
        assert_eq!(read.map(|file| (file.size, file.bytes)), expected, "{path} {size:?} {limit}");
    }
    assert_eq!(*vcs.0.lock().unwrap(), ["bin/run", "bin/run", "missing"]);
}

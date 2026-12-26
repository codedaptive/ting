// codechi:test zut
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use super::read_unnamed_twins::read_unnamed_twins;
use super::unnamed_fixture::unnamed_tree;
use ::shared::test_support::MemoryFileSource;
use ::shared::{DirListing, EntryKind, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};

struct FailingUnnamedPaths(MemoryFileSource);

impl FileSource for FailingUnnamedPaths {
    fn read_files(&self, requests: &[FileRequest], limit: u64) -> Vec<Result<FileRead, FileSourceError>> {
        self.0.read_files(requests, limit)
    }

    fn list_directory(&self, path: &Path) -> Result<DirListing, FileSourceError> {
        self.0.list_directory(path)
    }

    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> {
        Err(FileSourceError::Io("unnamed_paths failed".into()))
    }

    fn is_dir(&self, path: &Path) -> bool {
        self.0.is_dir(path)
    }

    fn canonicalize(&self, path: &Path) -> Result<PathBuf, FileSourceError> {
        self.0.canonicalize(path)
    }

    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        self.0.metadata(path)
    }
}

#[test]
fn zut_read_unnamed_twins_pairs_raw_paths_or_none_when_the_read_fails() {
    let root = Path::new("/p");
    let dir = Path::new("/p/gen");
    let tree = || unnamed_tree(root, &[b"gen/\xfftool"], EntryKind::File, vec![]);
    let plain: &dyn FileSource = &tree();
    let failing: &dyn FileSource = &FailingUnnamedPaths(tree());
    let raw = PathBuf::from(OsString::from_vec(b"/p/gen/\xfftool".to_vec()));
    for (name, files, expected) in [("plain", plain, Some(raw)), ("failing", failing, None)] {
        let entries = files.list_directory(dir).unwrap().unnamed;
        let twins: Vec<_> = read_unnamed_twins(files, root, dir, &entries)
            .into_iter()
            .map(|item| (item.key, item.classification, item.raw))
            .collect();
        assert_eq!(twins, [(("gen/".to_string(), 0), Some("gen/\u{FFFD}0".to_string()), expected)], "{name}");
    }
}

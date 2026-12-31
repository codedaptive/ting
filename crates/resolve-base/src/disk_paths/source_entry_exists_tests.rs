use super::source_entry_exists;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::{DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use std::path::{Path, PathBuf};

struct RefusedMetadata(FileSourceError);

impl FileSource for RefusedMetadata {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { panic!("unexpected read") }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { panic!("unexpected listing") }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { panic!("unexpected listing") }
    fn is_dir(&self, _: &Path) -> bool { panic!("unexpected directory probe") }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected canonicalize") }
    fn metadata(&self, path: &Path) -> Result<FileMetadata, FileSourceError> {
        assert_eq!(path, Path::new("/p/root/src/new.rs"));
        Err(self.0.clone())
    }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected link") }
}

#[test]
fn counts_entries_only_within_the_project_root() {
    let fixture = FileSourceFixture {
        files: vec![("root/file".into(), vec![]), ("x".into(), vec![])],
        dirs: vec!["root/dir".into()],
        links: vec![
            ("root/link".into(), "file".into()),
            ("root/broken".into(), "nowhere".into()),
        ],
        others: vec![],
        unnamed: vec![],
        unnamed_links: vec![],
    };
    let source = MemoryFileSource::from_fixture(Path::new("/p"), &fixture, None, false);
    let root = Path::new("/p/root");
    for (path, expected) in [
        ("file", true),
        ("dir", true),
        ("link", true),
        ("broken", false),
        ("missing", false),
        ("../x", false),
    ] {
        assert_eq!(source_entry_exists(&source, root, path), Ok(expected), "{path}");
    }
    for (error, expected) in [
        (FileSourceError::NotFound, Ok(false)),
        (FileSourceError::Io("permission denied".into()), Err(FileSourceError::Io("permission denied".into()))),
    ] {
        assert_eq!(source_entry_exists(&RefusedMetadata(error.clone()), root, "src/new.rs"), expected, "{error:?}");
    }
}

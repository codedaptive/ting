use super::ColdContext;
use crate::context::ResolutionContext;
use crate::test_support::assert_source_reads;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use std::path::Path;
use std::sync::Arc;
use ::shared::{DirListing, DirState, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use std::path::PathBuf;

pub(crate) struct DirectorySource;

impl FileSource for DirectorySource {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { panic!("unexpected read") }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { panic!("unexpected listing") }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { panic!("unexpected listing") }
    fn is_dir(&self, path: &Path) -> bool { path.ends_with("dir") }
    fn dir_state(&self, path: &Path) -> DirState {
        match path.file_name().and_then(|name| name.to_str()) {
            Some("dir") => DirState::Dir,
            Some("unread") => DirState::NotRead,
            _ => DirState::NotDir,
        }
    }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected canonicalize") }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("unexpected metadata") }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("unexpected link") }
}

#[test]
fn zut_cold_dir_state_preserves_source_evidence() {
    let ctx = ColdContext::with_source(Path::new("/p/root"), &[], &[], &[], &[], Arc::new(DirectorySource));
    for (path, state, is_dir) in [
        ("dir", DirState::Dir, true),
        ("missing", DirState::NotDir, false),
        ("unread", DirState::NotRead, false),
    ] {
        for _ in 0..2 {
            assert_eq!(ctx.dir_state(path), state, "{path}");
            assert_eq!(ctx.is_directory(path), is_dir, "{path}");
        }
    }
}

#[test]
fn with_source() {
    let root = Path::new("/p/root");
    let source = MemoryFileSource::from_fixture(root, &FileSourceFixture::contract(), None, false);
    assert_source_reads(&ColdContext::with_source(
        root,
        &[],
        &[],
        &[],
        &[],
        Arc::new(source),
    ));
    assert!(ColdContext::new(root, &[], &[], &[], &[])
        .file_source()
        .is_some());
}

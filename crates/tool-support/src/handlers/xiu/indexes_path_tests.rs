// codechi:test zit
use std::path::Path;

use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use super::indexes_path;
use super::indexes_path::indexes_path_with;
use crate::folder::{sparse_head_test_support::SparseHead, sparse_top_of};
use ::ccvcslib::VcsError;
use ::shared::{DirListing, FileMetadata, FileRead, FileRequest, FileSource, FileSourceError, UnnamedEntry};
use std::path::PathBuf;

struct NoCalls;

impl FileSource for NoCalls {
    fn read_files(&self, _: &[FileRequest], _: u64) -> Vec<Result<FileRead, FileSourceError>> { panic!("read_files") }
    fn list_directory(&self, _: &Path) -> Result<DirListing, FileSourceError> { panic!("list_directory") }
    fn unnamed_paths(&self, _: &Path) -> Result<Vec<(UnnamedEntry, PathBuf)>, FileSourceError> { panic!("unnamed_paths") }
    fn is_dir(&self, _: &Path) -> bool { panic!("is_dir") }
    fn canonicalize(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("canonicalize") }
    fn metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("metadata") }
    fn symlink_metadata(&self, _: &Path) -> Result<FileMetadata, FileSourceError> { panic!("symlink_metadata") }
    fn read_link(&self, _: &Path) -> Result<PathBuf, FileSourceError> { panic!("read_link") }
}

#[test]
fn indexability_rejects_unknown_before_calling_the_file_source() {
    let root = Path::new("/indexes-test");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("src/visible.rs".into(), b"fn visible() {}".to_vec()),
        ("src/other.rs".into(), b"fn other() {}".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    for (name, error, source, expected) in [
        ("unavailable with indexable file", VcsError::Unavailable, &files as &dyn FileSource, false),
        ("unavailable without any file call", VcsError::Unavailable, &NoCalls as &dyn FileSource, false),
        ("plain folder", VcsError::NotAWorkingCopy, &files as &dyn FileSource, true),
    ] {
        let vcs = SparseHead { root: root.to_path_buf(), error: Some(error), ..Default::default() };
        let top = sparse_top_of(&vcs, root);
        let counts = (vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed));
        for path in ["src/visible.rs", "src/other.rs"] {
            assert_eq!(indexes_path_with(&vcs, source, root, &top, path), expected, "{name}: {path}");
        }
        if !expected {
            assert_eq!((vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed)), counts, "{name}");
        }
    }
}

#[test]
fn indexability_reads_files_and_ignore_rules_from_the_supplied_source() {
    let root = Path::new("/indexes-test");
    let mut fixture = FileSourceFixture::contract();
    fixture.files.extend([
        ("src/visible.rs".into(), b"fn visible() {}".to_vec()),
        ("src/ignored.rs".into(), b"fn ignored() {}".to_vec()),
        ("src/.gitignore".into(), b"ignored.rs\n".to_vec()),
    ]);
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    let top = sparse_top_of(&shared::git::default_vcs(), root);
    for (path, expected) in [("src/visible.rs", true), ("src/ignored.rs", false)] {
        assert_eq!(indexes_path(&files, root, &top, path), expected, "{path}");
    }
}

// codechi:test rit
use super::{fake_vcs_tests::FakeVcs, OrphansIoOver};
use crate::orphans::{OrphansIo, SearchHits, TextHit};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use tool_support::queries_shared::{ChangedFile, ChangeStatus};
use vcs::{Revision, VcsError};

fn file(old_path: Option<&str>) -> ChangedFile {
    ChangedFile {
        path: "new/file.rs".into(),
        status: if old_path.is_some() { ChangeStatus::Renamed } else { ChangeStatus::Modified },
        old_path: old_path.map(str::to_owned),
        ranges: vec![], hunks: vec![], ranges_unread: false,
    }
}

#[test]
fn pre_image_reads_rename_from_old_path_at_merge_base() {
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(Some("old text".into())) };
    let io = OrphansIoOver { vcs: &vcs, files: &::source_files::DiskFileSource, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
    assert_eq!(io.pre_image(&file(Some("old/file.rs"))), Some("old text".into()));
    assert_eq!(*vcs.calls.borrow(), [(PathBuf::from("/fixture"), "abc123".into(), "old/file.rs".into())]);
}

#[test]
fn pre_image_reads_non_rename_from_current_path_at_merge_base() {
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(Some("content".into())) };
    let io = OrphansIoOver { vcs: &vcs, files: &::source_files::DiskFileSource, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
    assert_eq!(io.pre_image(&file(None)), Some("content".into()));
    assert_eq!(*vcs.calls.borrow(), [(PathBuf::from("/fixture"), "abc123".into(), "new/file.rs".into())]);
}

#[test]
fn pre_image_missing_or_error_is_none() {
    for answer in [Ok(None), Err(VcsError::Unavailable)] {
        let vcs = FakeVcs { calls: RefCell::new(vec![]), answer };
        let io = OrphansIoOver { vcs: &vcs, files: &::source_files::DiskFileSource, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
        assert_eq!(io.pre_image(&file(None)), None);
        assert_eq!(vcs.calls.borrow().len(), 1);
    }
}

#[test]
fn search_forwards_pattern_and_limit_and_returns_success() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| {
        calls.borrow_mut().push((pattern.to_owned(), max_hits));
        Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 })
    };
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(None) };
    let io = OrphansIoOver { vcs: &vcs, files: &::source_files::DiskFileSource, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &search };
    assert_eq!(io.search("a.*b", 37), Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 }));
    assert_eq!(*calls.borrow(), [("a.*b".into(), 37)]);
}

#[test]
fn search_forwards_pattern_and_limit_and_returns_error() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| { calls.borrow_mut().push((pattern.to_owned(), max_hits)); Err("search failed".into()) };
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(None) };
    let io = OrphansIoOver { vcs: &vcs, files: &::source_files::DiskFileSource, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &search };
    assert_eq!(io.search("x+", 19), Err("search failed".into()));
    assert_eq!(*calls.borrow(), [("x+".into(), 19)]);
}

#[test]
fn source_reads_memory_file() {
    let root = Path::new("/orphans-io-memory");
    let mut fixture = ::shared::test_support::FileSourceFixture::contract();
    fixture.files = vec![("src/a.rs".into(), b"fn memory() {}\n".to_vec())];
    let files = ::shared::test_support::MemoryFileSource::from_fixture(root, &fixture, None, false);
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(None) };
    let io = OrphansIoOver { vcs: &vcs, root, files: &files, merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
    for (path, expected) in [("src/a.rs", Some("fn memory() {}\n"))] {
        assert_eq!(io.source(path).as_deref(), expected, "{path}");
    }
}

mod integration {
    use super::*;
    use ::shared::test_support::TempDir;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    fn source_at(root: &Path, path: &str) -> Option<String> {
        let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(None) };
        OrphansIoOver { vcs: &vcs, root, files: &::source_files::DiskFileSource, merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) }.source(path)
    }

    #[test]
    fn source_reads_a_file_inside_the_root() {
        let root = TempDir::new("orphans-source-inside");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/a.rs"), "fn a() {}\n").unwrap();
        assert_eq!(source_at(&root.path, "src/a.rs"), Some("fn a() {}\n".into()));
    }

    #[cfg(unix)]
    #[test]
    fn source_refuses_a_symlink_leading_outside_the_root() {
        let root = TempDir::new("orphans-source-root");
        let outside = TempDir::new("orphans-source-outside");
        std::fs::write(outside.join("secret.rs"), "fn secret() {}\n").unwrap();
        symlink(outside.join("secret.rs"), root.join("escape.rs")).unwrap();
        assert_eq!(source_at(&root.path, "escape.rs"), None);
    }

    #[test]
    fn source_of_a_missing_file_is_none() {
        let root = TempDir::new("orphans-source-missing");
        assert_eq!(source_at(&root.path, "gone.rs"), None);
    }

    #[test]
    fn source_reads_invalid_utf8_lossily() {
        let root = TempDir::new("orphans-source-lossy");
        std::fs::write(root.join("bin.rs"), b"a\xffb\n").unwrap();
        assert_eq!(source_at(&root.path, "bin.rs"), Some("a\u{fffd}b\n".into()));
    }
}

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
    let io = OrphansIoOver { vcs: &vcs, read: &|_| None, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
    assert_eq!(io.pre_image(&file(Some("old/file.rs"))), Some("old text".into()));
    assert_eq!(*vcs.calls.borrow(), [(PathBuf::from("/fixture"), "abc123".into(), "old/file.rs".into())]);
}

#[test]
fn pre_image_reads_non_rename_from_current_path_at_merge_base() {
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(Some("content".into())) };
    let io = OrphansIoOver { vcs: &vcs, read: &|_| None, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
    assert_eq!(io.pre_image(&file(None)), Some("content".into()));
    assert_eq!(*vcs.calls.borrow(), [(PathBuf::from("/fixture"), "abc123".into(), "new/file.rs".into())]);
}

#[test]
fn pre_image_missing_or_error_is_none() {
    for answer in [Ok(None), Err(VcsError::Unavailable)] {
        let vcs = FakeVcs { calls: RefCell::new(vec![]), answer };
        let io = OrphansIoOver { vcs: &vcs, read: &|_| None, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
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
    let io = OrphansIoOver { vcs: &vcs, read: &|_| None, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &search };
    assert_eq!(io.search("a.*b", 37), Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 }));
    assert_eq!(*calls.borrow(), [("a.*b".into(), 37)]);
}

#[test]
fn search_forwards_pattern_and_limit_and_returns_error() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| { calls.borrow_mut().push((pattern.to_owned(), max_hits)); Err("search failed".into()) };
    let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(None) };
    let io = OrphansIoOver { vcs: &vcs, read: &|_| None, root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &search };
    assert_eq!(io.search("x+", 19), Err("search failed".into()));
    assert_eq!(*calls.borrow(), [("x+".into(), 19)]);
}

#[test]
fn source_forwards_the_path_and_decodes_the_bytes_lossily() {
    for (bytes, expected) in [
        (Some(b"fn a() {}\n".to_vec()), Some("fn a() {}\n")),
        (Some(b"a\xffb\n".to_vec()), Some("a\u{fffd}b\n")),
        (None, None),
    ] {
        let calls = RefCell::new(vec![]);
        let read = |path: &str| { calls.borrow_mut().push(path.to_owned()); bytes.clone() };
        let vcs = FakeVcs { calls: RefCell::new(vec![]), answer: Ok(None) };
        let io = OrphansIoOver { vcs: &vcs, root: Path::new("/fixture"), read: &read, merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()) };
        assert_eq!(io.source("src/a.rs").as_deref(), expected, "{bytes:?}");
        assert_eq!(*calls.borrow(), ["src/a.rs"], "{bytes:?}");
    }
}

// codechi:test zut
use super::path_read_with;
use crate::folder::{sparse_head_test_support::SparseHead, sparse_top_of};
use crate::handlers::xiu::{PathRead, Unread};
use ::ccvcslib::VcsError;
use ::shared::test_support::{FileSourceFixture, MemoryFileSource, TempDir};

#[test]
fn path_read_with_classifies_sparse_membership() {
    let dir = TempDir::new("path-read");
    let root = &dir.path;
    let mut fixture = FileSourceFixture::contract();
    fixture.files.push(("faulty/a.rs".into(), b"disk".to_vec()));
    fixture.files.push(("a.rs".into(), b"disk".to_vec()));
    let files = MemoryFileSource::from_fixture(root, &fixture, None, false);
    for (name, layered, error, revision_error, path, expected) in [
        ("flat held", false, None, false, "held/a.rs", "folder"),
        ("flat left", false, None, false, "left/a.rs", "left"),
        ("flat faulty", false, None, false, "faulty/a.rs", "unknown"),
        ("flat unavailable", false, Some(VcsError::Unavailable), false, "a.rs", "unknown"),
        ("flat plain", false, Some(VcsError::NotAWorkingCopy), false, "a.rs", "folder"),
        ("layered held", true, None, false, "held/a.rs", "folder"),
        ("layered left", true, None, false, "left/a.rs", "head"),
        ("layered left, revision failing", true, None, true, "left/a.rs", "left"),
        ("layered faulty", true, None, false, "faulty/a.rs", "head"),
        ("layered unavailable", true, Some(VcsError::Unavailable), false, "a.rs", "unknown"),
        ("layered failed", true, Some(VcsError::Failed("denied".into())), false, "a.rs", "unknown"),
        ("layered revision failure", true, None, true, "faulty/a.rs", "unknown"),
    ] {
        let vcs = SparseHead { root: root.clone(), error, revision_error, blob: Some((path, b"head")), ..Default::default() };
        let top = sparse_top_of(&vcs, root);
        let actual = match path_read_with(&vcs, root, &files, layered, &top, path) {
            PathRead::Folder => "folder",
            PathRead::View(Some(bytes)) if bytes == b"head" => "head",
            PathRead::View(_) => "other view",
            PathRead::Unread(Unread::LeftOut) => "left",
            PathRead::Unread(Unread::Unknown) => "unknown",
        };
        assert_eq!(actual, expected, "{name}");
    }
    let vcs = SparseHead { root: root.clone(), sparse_error: Some(VcsError::Unavailable), ..Default::default() };
    let top = sparse_top_of(&vcs, root);
    let counts = (vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed));
    for path in ["a.rs", "faulty/a.rs"] {
        assert!(matches!(path_read_with(&vcs, root, &files, false, &top, path), PathRead::Unread(Unread::Unknown)), "{path}");
    }
    assert_eq!((vcs.root_calls.load(std::sync::atomic::Ordering::Relaxed), vcs.sparse_calls.load(std::sync::atomic::Ordering::Relaxed)), counts);
}

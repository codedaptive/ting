// codechi:test rit
use super::ProjectIo;
use crate::orphans::{OrphansIo, SearchHits, TextHit};
use std::cell::RefCell;
use std::path::Path;
use tool_support::queries_shared::{ChangeStatus, ChangedFile};

// Reading a real file under the root is proved through `OrphansIoOver`, which reads through `ProjectIo`
// (orphans_io_over_orphans_io_tests.rs, `mod integration`).
#[test]
fn project_io_reads_no_pre_image_no_missing_file_and_forwards_search() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| {
        calls.borrow_mut().push((pattern.to_owned(), max_hits));
        Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 })
    };
    let io = ProjectIo { root: Path::new("/project-io-fixture-not-on-disk"), files: &::source_files::DiskFileSource, search: &search };
    let changed = ChangedFile { path: "src/a.rs".into(), status: ChangeStatus::Modified, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false };
    assert_eq!(io.pre_image(&changed), None, "pre_image");
    assert_eq!(io.source("src/a.rs"), None, "missing path");
    assert_eq!(io.search("a.*b", 37), Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 }), "search answer");
    assert_eq!(*calls.borrow(), [("a.*b".into(), 37)], "search forwarded");
}

#[test]
fn source_reads_project_memory() {
    let root = Path::new("/project-io-memory");
    let mut fixture = ::shared::test_support::FileSourceFixture::contract();
    fixture.files = vec![("src/a.rs".into(), b"fn memory() {}\n".to_vec())];
    let files = ::shared::test_support::MemoryFileSource::from_fixture(root, &fixture, None, false);
    let io = ProjectIo { root, files: &files, search: &|_, _| Ok(SearchHits::default()) };
    for (path, expected) in [("src/a.rs", Some("fn memory() {}\n"))] {
        assert_eq!(io.source(path).as_deref(), expected, "{path}");
    }
}

// codechi:test zit
use super::ProjectIo;
use crate::orphans::{OrphansIo, SearchHits, TextHit};
use ::shared::test_support::{FileSourceFixture, MemoryFileSource};
use ::shared::Language;
use std::cell::RefCell;
use std::sync::Arc;
use tool_support::folder::SparseTop;
use tool_support::project::test_project::TestProject;
use tool_support::queries_shared::{ChangeStatus, ChangedFile};

#[test]
fn project_io_reads_no_pre_image_no_missing_file_and_forwards_search() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| {
        calls.borrow_mut().push((pattern.to_owned(), max_hits));
        Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 })
    };
    let fixture = TestProject::new("project-io-missing", &[("src/a.rs", Language::Rust, 1)], false);
    let project = fixture.open();
    let io = ProjectIo { project: &project, top: &SparseTop::Held, search: &search };
    let changed = ChangedFile { path: "src/a.rs".into(), status: ChangeStatus::Modified, old_path: None, ranges: vec![], hunks: vec![], ranges_unread: false };
    assert_eq!(io.pre_image(&changed), None, "pre_image");
    assert_eq!(io.source("src/a.rs"), None, "missing path");
    assert_eq!(io.search("a.*b", 37), Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 }), "search answer");
    assert_eq!(*calls.borrow(), [("a.*b".into(), 37)], "search forwarded");
}

#[test]
fn source_reads_project_memory_unless_membership_is_unknown() {
    let index = TestProject::new("project-io-memory", &[("src/a.rs", Language::Rust, 1)], false);
    let mut fixture = FileSourceFixture::contract();
    fixture.files = vec![("src/a.rs".into(), b"fn memory() {}\n".to_vec()), ("bin.rs".into(), b"a\xffb\n".to_vec())];
    let files = MemoryFileSource::from_fixture(index.root(), &fixture, None, false);
    let project = index.open().with_file_source(Arc::new(files));
    for (path, top, expected) in [
        ("src/a.rs", SparseTop::Held, Some("fn memory() {}\n")),
        ("bin.rs", SparseTop::Held, Some("a\u{fffd}b\n")),
        ("src/a.rs", SparseTop::Unknown, None),
    ] {
        let io = ProjectIo { project: &project, top: &top, search: &|_, _| Ok(SearchHits::default()) };
        assert_eq!(io.source(path).as_deref(), expected, "{path} {top:?}");
    }
}

#[cfg(unix)]
#[test]
fn source_refuses_a_symlink_leading_outside_the_root() {
    let fixture = TestProject::new("project-io-root", &[], false);
    let outside = ::shared::test_support::TempDir::new("project-io-outside");
    std::fs::write(outside.join("secret.rs"), "fn secret() {}\n").unwrap();
    std::fs::write(fixture.root().join("inside.rs"), "fn inside() {}\n").unwrap();
    std::os::unix::fs::symlink(outside.join("secret.rs"), fixture.root().join("escape.rs")).unwrap();
    let project = fixture.open();
    let io = ProjectIo { project: &project, top: &SparseTop::Held, search: &|_, _| Ok(SearchHits::default()) };
    for (path, expected) in [("inside.rs", Some("fn inside() {}\n")), ("escape.rs", None)] {
        assert_eq!(io.source(path).as_deref(), expected, "{path}");
    }
}

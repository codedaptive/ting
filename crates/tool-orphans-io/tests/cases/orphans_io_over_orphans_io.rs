use source_memory::MemorySource;
use vcs_fake::Repository;
use tool_orphans_io::OrphansIoOver;
use tool_orphans_model::OrphansIo;
use tool_orphans_model::SearchHits;
use tool_orphans_model::TextHit;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use ccvcslib::{Revision, Vcs, VcsError};
use vcs_steps::Step;

fn fixture(file: Option<(&str, &str)>) -> (Repository, Revision) {
    let root = Path::new("/fixture");
    let vcs = Repository::default();
    vcs.make_repository(root).unwrap();
    if let Some((path, text)) = file {
        vcs.apply(root, Step::Write(path, text)).unwrap();
        vcs.stage_all(root).unwrap();
    }
    let base = vcs.commit_index(root, "a", "a@b", "base").unwrap();
    (vcs, base)
}

#[test]
fn pre_image_reads_rename_from_old_path_at_merge_base() {
    let (vcs, base) = fixture(Some(("old/file.rs", "old text")));
    let io = OrphansIoOver { vcs: &vcs, sources: &MemorySource::default(), root: Path::new("/fixture"), merge_base: base.clone(), search: &|_, _| Ok(SearchHits::default()) };
    assert_eq!(io.pre_image("old/file.rs"), Some("old text".into()));
    assert_eq!(*vcs.file_reads.borrow(), [(PathBuf::from("/fixture"), base.0, "old/file.rs".into())]);
}

#[test]
fn pre_image_reads_non_rename_from_current_path_at_merge_base() {
    let (vcs, base) = fixture(Some(("new/file.rs", "content")));
    let io = OrphansIoOver { vcs: &vcs, sources: &MemorySource::default(), root: Path::new("/fixture"), merge_base: base.clone(), search: &|_, _| Ok(SearchHits::default()) };
    assert_eq!(io.pre_image("new/file.rs"), Some("content".into()));
    assert_eq!(*vcs.file_reads.borrow(), [(PathBuf::from("/fixture"), base.0, "new/file.rs".into())]);
}

#[test]
fn pre_image_missing_or_error_is_none() {
    for fail in [false, true] {
        let (vcs, base) = fixture(None);
        if fail {
            vcs.apply(Path::new("/fixture"), Step::Fail("file_at_revision", VcsError::Unavailable)).unwrap();
        }
        let io = OrphansIoOver { vcs: &vcs, sources: &MemorySource::default(), root: Path::new("/fixture"), merge_base: base.clone(), search: &|_, _| Ok(SearchHits::default()) };
        assert_eq!(io.pre_image("new/file.rs"), None);
        assert_eq!(vcs.file_reads.borrow().len(), 1);
    }
}

#[test]
fn search_forwards_pattern_and_limit_and_returns_success() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| {
        calls.borrow_mut().push((pattern.to_owned(), max_hits));
        Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 })
    };
    let vcs = Repository::default();
    let io = OrphansIoOver { vcs: &vcs, sources: &MemorySource::default(), root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &search };
    assert_eq!(io.search("a.*b", 37), Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 }));
    assert_eq!(*calls.borrow(), [("a.*b".into(), 37)]);
}

#[test]
fn search_forwards_pattern_and_limit_and_returns_error() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| { calls.borrow_mut().push((pattern.to_owned(), max_hits)); Err("search failed".into()) };
    let vcs = Repository::default();
    let io = OrphansIoOver { vcs: &vcs, sources: &MemorySource::default(), root: Path::new("/fixture"), merge_base: Revision("abc123".into()), search: &search };
    assert_eq!(io.search("x+", 19), Err("search failed".into()));
    assert_eq!(*calls.borrow(), [("x+".into(), 19)]);
}

fn source(sources: &MemorySource, path: &str) -> Option<String> {
    OrphansIoOver {
        vcs: &Repository::default(), sources, root: Path::new("/fixture"),
        merge_base: Revision("abc123".into()), search: &|_, _| Ok(SearchHits::default()),
    }.source(path)
}

#[test]
fn source_reads_a_file_inside_the_root() {
    let mut sources = MemorySource::default();
    sources.insert("/fixture/src/a.rs", "fn a() {}\n", 1);
    assert_eq!(source(&sources, "src/a.rs").as_deref(), Some("fn a() {}\n"));
}

#[test]
fn oversized_source_comes_from_the_supplied_tree() {
    let mut sources = MemorySource::default();
    let text = "x".repeat(source_data::MAX_SOURCE_FILE_SIZE_BYTES as usize + 1);
    sources.insert("/fixture/large.rs", text.as_bytes(), 1);
    assert_eq!(source(&sources, "large.rs"), Some(text));
}

#[test]
fn source_refuses_a_symlink_leading_outside_the_root() {
    let mut sources = MemorySource::default();
    sources.insert("/outside/secret.rs", "secret", 1);
    sources.symlink("/fixture/escape.rs", "/outside/secret.rs");
    assert_eq!(source(&sources, "escape.rs"), None);
}

#[test]
fn source_of_a_missing_file_is_none() {
    assert_eq!(source(&MemorySource::default(), "gone.rs"), None);
}

#[test]
fn source_reads_invalid_utf8_lossily() {
    let mut sources = MemorySource::default();
    sources.insert("/fixture/bin.rs", b"a\xffb\n", 1);
    assert_eq!(source(&sources, "bin.rs"), Some("a\u{fffd}b\n".into()));
}

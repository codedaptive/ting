use tool_orphans_io::ProjectIo;
use tool_orphans_model::OrphansIo;
use tool_orphans_model::SearchHits;
use tool_orphans_model::TextHit;
use std::cell::RefCell;
use std::path::Path;

#[test]
fn project_io_reads_no_pre_image_no_missing_file_and_forwards_search() {
    let calls = RefCell::new(vec![]);
    let search = |pattern: &str, max_hits| {
        calls.borrow_mut().push((pattern.to_owned(), max_hits));
        Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 })
    };
    let io = ProjectIo { sources: &source_memory::MemorySource::default(), root: Path::new("/project-io-fixture-not-on-disk"), search: &search };
    assert_eq!(io.pre_image("src/a.rs"), None, "pre_image");
    assert_eq!(io.source("src/a.rs"), None, "missing path");
    assert_eq!(io.search("a.*b", 37), Ok(SearchHits { hits: vec![TextHit { path: "a.rs".into(), line: 7, text: "match".into() }], truncated: true, unread: 2 }), "search answer");
    assert_eq!(*calls.borrow(), [("a.*b".into(), 37)], "search forwarded");
}

use index_data::{IndexPhase, IndexResult};
use index_extract::{FileOutcome, IndexPoolEvents};
use source_memory::MemorySource;
use std::cell::RefCell;
use std::time::Duration;

#[test]
fn pool_contract() {
    let mut files = MemorySource::default();
    let paths = ["first.rs", "second.rs", "third.rs"].map(String::from);
    for path in &paths {
        files.insert(path.as_str(), "fn test() {}", 1);
    }
    let mut result = IndexResult::<()>::new(3, 0.0);
    let reports = RefCell::new(Vec::new());
    let mut events = IndexPoolEvents {
        sources: &files,
        root: "".as_ref(),
        paths: &paths,
        overrides: &Default::default(),
        budget: &|_, path| match path {
            "first.rs" => Some(Duration::from_millis(20)),
            "second.rs" => Some(Duration::ZERO),
            _ => None,
        },
        indexed_at: 123,
        per_batch: 2,
        result: &mut result,
        buffer: Vec::new(),
        written: 0,
        failure: None,
        write: &mut |batch| {
            assert_eq!(batch.iter().map(|b| b.path.as_str()).collect::<Vec<_>>(), ["first.rs", "second.rs"]);
            Err(graph_data::GraphError::ReadOnly)
        },
        progress: &mut |p| {
            assert_eq!((p.phase, p.total), (IndexPhase::Parsing, 3));
            let item = paths.iter().position(|s| Some(s) == p.current_file.as_ref()).unwrap();
            reports.borrow_mut().push((p.current, item));
        },
        cancelled: &|| false,
        handed: 0,
    };
    index_pool_api::contracts::check(
        &mut events,
        |_, (bundle, after)| {
            assert_eq!(bundle.outcome, FileOutcome::Errored);
            assert_eq!(bundle.record.as_ref().unwrap().indexed_at, 123);
            let item = paths.iter().position(|s| *s == bundle.path).unwrap();
            (item, *after)
        },
        |_| reports.borrow().clone(),
    );
    assert_eq!(events.failure, Some(graph_data::GraphError::ReadOnly));
    assert_eq!(events.buffer.len(), 2);
    assert_eq!(events.result.files_errored, 2);
    assert_eq!(events.result.timings.extract_ms, 60.0);
}

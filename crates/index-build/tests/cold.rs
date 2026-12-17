#[path = "support/project.rs"]
mod support;
use index_build::index_repo;
use index_search::NoSearchSink;
use search_sink_fake::{RecordingSearchSink, SinkCall};
use index_types::{IndexOptions, ResolutionOutcome};
use index_data::{IndexPhase, IndexProgress};
use shared_model::EdgeKind;
use store_handle::Store;
use support::project;

#[test]
fn a_store_write_that_fails_ends_the_build_with_its_error() {
    let (root, writer) = project("index-repo-write-fails");
    let path = writer.path().to_path_buf();
    drop(writer);
    let reader = Store::open_reader(&path).unwrap();
    let outcome = index_repo(&root, &reader, &support::options(), &mut NoSearchSink, &mut |_| {}, None);
    assert!(outcome.is_err(), "a reader cannot be written: {outcome:?}");
}

#[test]
fn the_cold_build_publishes_its_resolved_rows_in_one_search_rebuild() {
    let (root, store) = project("index-repo-build");
    let options = IndexOptions { threads: 2, indexed_at: Some(42), ..support::options() };
    let mut reports: Vec<IndexProgress> = Vec::new();
    let mut report = |p: &IndexProgress| reports.push(p.clone());
    let mut sink = RecordingSearchSink::default();
    let result = index_repo(&root, &store, &options, &mut sink, &mut report, None).unwrap();
    assert!(result.success && !result.cancelled);
    assert_eq!(result.files_discovered, 4);
    assert_eq!((result.files_indexed, result.files_errored, result.files_skipped), (4, 0, 0));
    assert_eq!(result.errors.len(), 1);
    assert_eq!(result.errors[0].code.as_deref(), Some("parse_error"));
    let counts = store.counts().unwrap();
    assert_eq!(counts.files, 4, "the module root and recovered file are recorded too");
    assert_eq!((counts.nodes, counts.edges), (result.nodes_created, result.edges_created));
    let ResolutionOutcome::Ran(run) = &result.resolution else {
        panic!("resolution did not run: {:?}", result.resolution)
    };
    assert_eq!(run.stats.total, result.references_stored);
    assert_eq!(counts.pending_references, 0, "resolved rows are deleted, the rest parked");
    assert!(store.all_files().unwrap().iter().all(|f| f.indexed_at == 42));
    assert_eq!(reports.first().map(|p| p.phase), Some(IndexPhase::Scanning));
    let mut current = 0;
    let files: Vec<_> = reports
        .iter()
        .filter_map(|p| {
            if p.phase != IndexPhase::Parsing || p.current <= current {
                return None;
            }
            current = p.current;
            p.current_file.clone()
        })
        .collect();
    assert_eq!(files, vec!["src/a.rs", "src/b.rs", "src/broken.rs", "src/lib.rs"], "discovery order");
    assert_eq!(
        reports.iter().filter(|p| p.phase == IndexPhase::Storing && p.total > 0).last().map(|p| p.current),
        Some(4)
    );

    let a = &store.nodes_by_name("a").unwrap()[0];
    let b = &store.nodes_by_name("b").unwrap()[0];
    let calls = store.edges_out(&a.id, &[EdgeKind::Calls]).unwrap();
    assert!(calls.iter().any(|e| e.target == b.id), "{calls:?}");

    let mut stored = Vec::new();
    for file in store.all_files().unwrap() {
        stored.extend(store.nodes_by_file(&file.path).unwrap().into_iter().map(|n| n.id));
    }
    assert_eq!(stored.len(), result.nodes_created);
    let revision = store.content_revision().unwrap();
    assert_eq!(
        sink.calls,
        vec![SinkCall::Rebuild { node_ids: stored }, SinkCall::Begin, SinkCall::Stamp { revision }, SinkCall::Commit]
    );
    assert!(result.warnings.is_empty());
}

#[test]
fn sidecar_failure_leaves_an_unresolved_build_successful_with_its_references_pending() {
    let (root, store) = project("index-repo-search-fails");
    let options = IndexOptions { resolve: false, ..support::options() };
    let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
    let result = index_repo(&root, &store, &options, &mut sink, &mut |_| {}, None).unwrap();
    assert!(result.success && matches!(result.resolution, ResolutionOutcome::NotRun { .. }));
    assert!(result.references_stored > 0);
    assert_eq!(store.counts().unwrap().pending_references, result.references_stored);
    assert_eq!(result.warnings.len(), 1, "{:?}", result.warnings);
}

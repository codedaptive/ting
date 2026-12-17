use graph_api::{CountReads, FileWrites, SyncReads};
use graph_data::{GraphError, StoreBatch};
use graph_memory::MemoryGraph;
use index_resolution::resolve_scoped_step;
use index_types::{IndexOptions, ResolutionOutcome};
use resolve_store_driver::ResolutionWriter;
use shared_model::UnresolvedReference;

fn writer(graph: &MemoryGraph) -> ResolutionWriter<'_> {
    ResolutionWriter {
        graph, scope: graph,
        commit: Box::new(|edges, ids, failed| graph.persist_resolve_batch(edges, ids, failed)),
    }
}

#[test]
fn scope_selects_the_driver() {
    for (scope, tried) in [(Some(vec![]), 0), (Some(vec!["a.rs".into()]), 1), (None, 2)] {
        let graph = MemoryGraph::default();
        let references = ["a.rs", "b.rs"].map(|path| UnresolvedReference {
            file_path: Some(path.into()), reference_name: "missing".into(), ..Default::default()
        });
        graph.write_batch(&StoreBatch { references: &references, ..Default::default() }).unwrap();
        let options = IndexOptions { parallel_resolve: scope.is_some(), resolve_workers: Some(2), ..Default::default() };
        let mut result = index_data::IndexResult::new(2, 0.0);
        result.references_stored = 2;
        let mut progress = vec![];
        let outcome = resolve_scoped_step(&graph, writer, |_, _, _, _, _| panic!(), ".".as_ref(),
            &options, &mut result, &mut |p| progress.push((p.current, p.total)), scope.as_deref());
        let ResolutionOutcome::Ran(run) = outcome else { panic!("{outcome:?}") };
        assert_eq!(run.stats.total, tried);
        assert_eq!(graph.counts().unwrap().pending_references, 2 - tried);
        assert_eq!(progress[0], (0, 2));
        if tried == 1 {
            assert!(graph.pending_references_in_files_after(&["a.rs".into()], 0, 2, None).unwrap().is_empty());
        }
    }
    for (requested, expected) in [(0, 5000), (3, 3)] {
        let graph = MemoryGraph::default();
        let options = IndexOptions {
            parallel_resolve: true, resolve_workers: Some(30), resolve_batch: requested, ..Default::default()
        };
        let mut result = index_data::IndexResult::new(0, 0.0);
        let outcome = resolve_scoped_step(&graph, |_| panic!(), |graph, _, pool, batch, _| {
            assert_eq!((pool.workers, batch), (16, expected));
            Ok(resolve_store_results::StoreResolution { counts: graph.counts()?, ..Default::default() })
        }, ".".as_ref(), &options, &mut result, &mut |_| {}, None);
        assert!(matches!(outcome, ResolutionOutcome::Ran(_)));
    }
}

#[test]
fn skips_and_failures() {
    let graph = MemoryGraph::default();
    for (cancelled, resolve) in [(true, true), (false, false), (false, true)] {
        let options = IndexOptions { resolve, parallel_resolve: true, resolve_workers: Some(2), ..Default::default() };
        let mut result = index_data::IndexResult::new(0, 0.0);
        result.cancelled = cancelled;
        let mut reports = 0;
        let outcome = resolve_scoped_step(&graph, |_| panic!(), |_, _, _, _, _| Err(GraphError::ReadOnly),
            ".".as_ref(), &options, &mut result, &mut |_| reports += 1, None);
        if cancelled || !resolve {
            assert_eq!(reports, 0);
            assert!(matches!(outcome, ResolutionOutcome::NotRun { .. }));
        } else {
            assert_eq!(reports, 1);
            assert!(matches!(outcome, ResolutionOutcome::Failed { error } if error == GraphError::ReadOnly.to_string()));
        }
        assert_eq!(result.edges_created, 0);
    }
}

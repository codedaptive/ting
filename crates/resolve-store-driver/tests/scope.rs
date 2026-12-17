mod support;

use resolve_base_store::StoreContext;
use support::writer;
use resolve_test_project::call_project;
use graph_memory::MemoryGraph;
use graph_api::{CountReads, ReferenceReads};
use resolve_store_driver::resolve_store_references_in_files_with_progress;

#[test]
fn scoped_resolution_persists_only_selected_files_and_reports_after_each_batch() {
    let t = call_project(51, |_| MemoryGraph::default(), graph_api::FileWrites::write_batch);
    let ctx = StoreContext::new(&t.store, t.root());
    let mut progress = Vec::new();
    let mut run = |files: &[String]| {
        resolve_store_references_in_files_with_progress(
            &writer(&t.store), &ctx, None, files, 101, &mut |n| progress.push(n),
        ).unwrap()
    };
    assert_eq!(run(&[]).stats.total, 0);
    let result = run(&["a.ts".into()]);
    assert_eq!(progress, [100, 101, 102]);
    assert_eq!((result.stats.total, result.deleted, result.parked), (102, 51, 51));
    assert_eq!(result.counts, t.store.counts().unwrap());
    let pending = t.store.pending_references_after(0, 500, None).unwrap();
    assert_eq!(pending.len(), 102);
    assert!(pending.iter().all(|r| r.file_path.as_deref() == Some("b.ts")));
}

#[test]
fn no_progress_driver_clamps_zero_and_commit_failure_reports_nothing() {
    use resolve_store_driver::{resolve_store_references, resolve_store_references_with_progress};
    let t = call_project(1, |_| MemoryGraph::default(), graph_api::FileWrites::write_batch);
    let ctx = StoreContext::new(&t.store, t.root());
    let mut target = writer(&t.store);
    target.commit = Box::new(|_, _, _| Err(graph_data::GraphError::ReadOnly));
    let err = resolve_store_references_with_progress(&target, &ctx, None, 0, &mut |_| panic!("uncommitted")).unwrap_err();
    assert_eq!(err, graph_data::GraphError::ReadOnly);
    assert_eq!(t.store.counts().unwrap().pending_references, 4);
    let run = resolve_store_references(&writer(&t.store), &ctx, None, 0).unwrap();
    assert_eq!((run.deleted, run.parked, run.counts.pending_references), (2, 2, 0));
    let empty = resolve_store_references(&writer(&t.store), &ctx, None, 1).unwrap();
    assert_eq!(empty.stats.total, 0);
}

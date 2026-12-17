//! A lost worker on the first or a later batch must not lose or duplicate a write.

mod support;

use resolve_base_store::StoreContext;
use resolve_chunk_queue::ToWorker;
use resolve_driver::ReferenceResolver;
use resolve_resolver_pool::{FromWorker, ResolverPool};
use resolve_store_driver::{drive_parallel, resolve_store_references_with_progress, ParallelResolve};
use resolve_store_results::ChunkOut;
use shared_model::EdgeKind;
use std::sync::atomic::{AtomicBool, Ordering};
use graph_api::{EdgeReads, ReferenceReads};
use support::writer;
use resolve_test_project::call_project;
use graph_memory::MemoryGraph;

#[test]
fn the_writer_replays_failed_batches_and_keeps_prior_commits() {
    let baseline = call_project(4, |_| MemoryGraph::default(), graph_api::FileWrites::write_batch);
    let ctx = StoreContext::new(&baseline.store, baseline.root());
    let expected = resolve_store_references_with_progress(&writer(&baseline.store), &ctx, None, 2, &mut |_| {}).unwrap();
    for failed_batch in [0, 1, 2] {
        let t = call_project(4, |_| MemoryGraph::default(), graph_api::FileWrites::write_batch);
        let options = ParallelResolve { workers: 2, chunk: 2, min_refs: 0 };
        let failed = AtomicBool::new(false);
        let root = t.root();
        let db = &t.store;
        let mut ticks = Vec::new();
        let result = drive_parallel(
            &writer(&t.store),
            &StoreContext::new(&t.store, &root),
            &|| Ok(()),
            options, 2, 1, |scope, workers| {
            ResolverPool::start_with(scope, workers, |worker, inbox, out| {
                let ctx = StoreContext::new(db, root.clone());
                let resolver = ReferenceResolver::new(&ctx);
                out.send(FromWorker::Ready { worker }).unwrap();
                while let Ok(message) = inbox.recv() {
                    let ToWorker::Chunk { batch, index, refs } = message else { continue };
                    if batch == failed_batch {
                        failed.store(true, Ordering::SeqCst);
                        out.send(FromWorker::Failed { worker, batch, index, reason: "read error".into() }).unwrap();
                        continue;
                    }
                    let result = resolver.resolve_all(&refs);
                    let chunk = ChunkOut {
                        edges: resolver.create_edges(&result.resolved),
                        resolved: result.resolved,
                        unresolved: result.unresolved,
                        stats: result.stats,
                        ..Default::default()
                    };
                    out.send(FromWorker::Done { batch, index, out: chunk }).unwrap();
                }
            })
        }, &mut |n| ticks.push(n)).unwrap();
        assert!(failed.load(Ordering::SeqCst));
        assert_eq!(result, expected);
        assert_eq!(ticks, (2..=16).step_by(2).collect::<Vec<_>>());
        for id in ["caller-a.ts", "caller-b.ts"] {
            let kinds = [EdgeKind::Calls.into()];
            assert_eq!(t.store.edges_out(id, &[]).unwrap(), baseline.store.edges_out(id, &[]).unwrap());
            assert_eq!(t.store.references_from(id, &kinds).unwrap(), baseline.store.references_from(id, &kinds).unwrap());
        }
    }
}

#[test]
fn idle_failure_follows_the_commit_and_precedes_the_final_report() {
    use graph_api::CountReads;
    use graph_data::GraphError;
    let t = call_project(1, |_| MemoryGraph::default(), graph_api::FileWrites::write_batch);
    let defaults = ParallelResolve::default();
    assert_eq!((defaults.workers, defaults.chunk, defaults.min_refs), (4, 500, 150_000));
    let err = drive_parallel(
        &writer(&t.store), &StoreContext::new(&t.store, t.root()),
        &|| Err(GraphError::Busy("idle".into())), defaults, 0, 1,
        |_, _| panic!("small project"), &mut |_| panic!("no final report"),
    ).unwrap_err();
    assert_eq!(err, GraphError::Busy("idle".into()));
    assert_eq!(t.store.counts().unwrap().pending_references, 3);
}

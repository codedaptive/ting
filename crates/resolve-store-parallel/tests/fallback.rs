//! A lost worker on the first or a later batch must not lose or duplicate a write.

mod support;

use resolve_base::store_context::StoreContext;
use resolve_chunk_queue::ToWorker;
use resolve_driver::ReferenceResolver;
use resolve_resolver_pool::{FromWorker, ResolverPool};
use resolve_store_driver::{drive_parallel, resolve_store_references_with_progress, ParallelResolve};
use resolve_store_results::ChunkOut;
use shared::EdgeKind;
use std::sync::atomic::{AtomicBool, Ordering};
use store::Store;
use support::project;

#[test]
fn the_writer_replays_failed_batches_and_keeps_prior_commits() {
    let baseline = project(4);
    let ctx = StoreContext::new(&baseline.store, baseline.root());
    let expected = resolve_store_references_with_progress(&baseline.store, &ctx, None, 2, &mut |_| {}).unwrap();
    for failed_batch in [0, 1, 2] {
        let t = project(4);
        let options = ParallelResolve { workers: 2, chunk: 2, min_refs: 0 };
        let failed = AtomicBool::new(false);
        let root = t.root();
        let db = t.store.path();
        let mut ticks = Vec::new();
        let result = drive_parallel(&t.store, &root, options, 2, 1, |scope, workers| {
            ResolverPool::start_with(scope, workers, |worker, inbox, out| {
                let store = Store::open_reader(db).unwrap();
                let ctx = StoreContext::new(&store, root.clone());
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

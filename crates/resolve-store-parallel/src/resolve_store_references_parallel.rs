//! `resolve_store_references_parallel`: `resolve_store_references_with_progress`, with large batches resolved by a
//! pool of reader threads.

use std::path::Path;

use resolve_store_driver::{drive_parallel, ParallelResolve};
use resolve_resolver_pool::ResolverPool;
use crate::store_worker::store_worker;
use resolve_store_results::StoreResolution;
use ::store_handle::Store;
use graph_data::GraphError;
use resolve_base_store::StoreContext;

/// The fewest references a batch holds for the pool to take it (resolver-pool.ts:47 `MIN_PARALLEL_BATCH`,
/// :322-324 `worthParallel`): a smaller batch costs more to fan out than to resolve here.
const FAN_OUT_FROM: usize = 1_000;

/// Resolves the pending references of `store`, the index of the project at `root`, and writes each batch in batch
/// order, as `resolve_store_references_with_progress` does over a fresh `StoreContext` with a
/// `JsImportResolver`, and with the same result: the same edges, deleted and parked rows, and counts (the fork's
/// `resolveAndPersistBatched` with its worker pool, resolution/index.ts:2824-3079).
///
/// Batches of at least 1_000 references are cut into chunks of about `options.chunk` (`plan_chunks`: references at
/// one site never split) and resolved by up to `options.workers` threads, each with its own read-only store connection
/// (`store`'s file); this thread writes every batch, in order. The pool starts up front when `options.workers` is at least 2
/// and the store holds at least `options.min_refs` pending references, or part way when the sequential batches'
/// rate projects enough work left. Without a pool (one worker, a missed gate, a pool that cannot start or fails)
/// the batches are resolved here, so the caller has no fallback to run.
///
/// In the dependents phase, a pooled batch has the next batch read before its own writes and, when it is large
/// enough to fan out, begun on the pool behind it (`read_ahead`); that begun run is kept only when the batch's edges
/// and type-member edges hold no `extends` or `implements` edge (`may_pipeline`), else it is discarded and the next
/// batch begun again after the writes. Reading ahead is safe: the writes touch only reference rows at or below the last
/// row id read, and a kept run's writes add no supertype edge a worker reads.
///
/// `progress` gets the number of references tried so far in the run, strictly rising, at most 100 apart while a
/// batch resolves, the last report of each batch after its writes.
///
/// Errors: the first store error, after the batches before it were persisted and reported.
pub fn resolve_store_references_parallel(
    store: &Store,
    root: &Path,
    options: ParallelResolve,
    batch_size: usize,
    progress: &mut dyn FnMut(usize),
) -> Result<StoreResolution, GraphError> {
    drive_parallel(
        &crate::store_writer(store),
        &StoreContext::new(store, root),
        &|| Ok(store.fold_wal()?),
        options,
        batch_size,
        FAN_OUT_FROM,
        |scope, workers| {
            let db = store.path().to_path_buf();
            ResolverPool::start_with(scope, workers, move |worker, inbox, outbox| {
                store_worker(worker, &db, root, inbox, outbox)
            })
        },
        progress,
    )
}

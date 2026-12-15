//! `drive_parallel`: the parallel store driver, with its pool starter and fan-out size given.

use std::path::Path;
use std::thread::Scope;
use std::time::Duration;

use super::parallel_resolve::ParallelResolve;
use super::parallel_run::ParallelRun;
use super::resolver_pool::ResolverPool;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;
use ::store::StoreError;

/// `resolve_store_references_parallel`, with the batches the pool takes (at least `fan_out_from` references) and
/// the pool (`start(scope, workers)`) given, so tests can fan out small batches and start failing pools.
///
/// The writer's `StoreContext` on `store` and `root`, with a `JsImportResolver`, resolves every batch the pool does
/// not and writes every batch, in batch order, on this thread. The pool starts up front when `options.workers` is at
/// least 2 and the store holds at least `options.min_refs` pending references (index.ts:2824-2827), or later from
/// the sequential batches' rate (`persist_sequential`); at most once. The walk is `run_phase`'s two phases,
/// prerequisites first. A batch the pool fails on, or cannot begin, is resolved here, and the pool is gone for the
/// rest of the run. `progress` gets the references tried so far, strictly rising (a report not above the last one
/// is skipped, as when a batch the pool failed on is tried again here), the last report of each batch after its
/// writes. The result's `counts` are the store's after the run.
///
/// Errors: the first store error, after the batches before it were persisted and reported.
pub(crate) fn drive_parallel<'env, S>(
    store: &Store,
    root: &Path,
    options: ParallelResolve,
    batch_size: usize,
    fan_out_from: usize,
    mut start: S,
    progress: &mut dyn FnMut(usize),
) -> Result<StoreResolution, StoreError>
where
    S: for<'scope> FnMut(&'scope Scope<'scope, 'env>, usize) -> Option<ResolverPool<'scope>>,
{
    let _tests = store.test_scope()?;
    let ctx = StoreContext::new(store, root);
    let imports = JsImportResolver::new();
    let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
    let total = store.counts()?.pending_references;
    let mut reported = 0;
    let mut report = |n: usize| {
        if n > reported {
            reported = n;
            progress(n);
        }
    };
    // This scope opens no store bracket of its own: an index build runs it inside the ones its callers open,
    // `Store::with_cold_build` (`build_project_index`) and `Store::with_bulk_index_window` (`link_and_prune`).
    // `run_batch` holds the pool-idle boundary, where the writer folds the WAL.
    let mut out = std::thread::scope(|scope| {
        let mut start = |workers| start(scope, workers);
        let mut run = ParallelRun {
            store,
            ctx: &ctx,
            resolver: &resolver,
            options,
            fan_out_from,
            total,
            start: &mut start,
            pool: None,
            engage_tried: false,
            sequential_time: Duration::ZERO,
            sequential_refs: 0,
            batches_since_idle: 0,
            out: StoreResolution::default(),
            progress: &mut report,
        };
        if options.workers >= 2 && total >= options.min_refs {
            run.engage_tried = true;
            run.pool = (run.start)(options.workers);
        }
        run.run_phase(false, batch_size)?;
        run.run_phase(true, batch_size)?;
        Ok::<_, StoreError>(run.out)
    })?;
    out.counts = store.counts()?;
    Ok(out)
}

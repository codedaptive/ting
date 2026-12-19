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
    let total = store.pending_references_count()?;
    let mut reported = 0;
    let mut report = |n: usize| {
        if n > reported {
            reported = n;
            progress(n);
        }
    };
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

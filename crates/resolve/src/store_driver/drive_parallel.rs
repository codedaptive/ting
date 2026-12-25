use std::ops::ControlFlow;
use std::thread::Scope;
use std::time::Duration;

use super::drive_parallel_job::DriveParallelJob;
use super::parallel_resolution::ParallelResolution;
use super::parallel_run::ParallelRun;
use super::pool_start::PoolStart;
use super::pool_up_front::pool_up_front;
use super::resolver_pool::ResolverPool;
use super::run_total::run_total;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::StoreError;

pub(super) fn drive_parallel<'env, S>(
    job: DriveParallelJob<'_>,
    mut start: S,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<ParallelResolution, StoreError>
where
    S: for<'scope> FnMut(&'scope Scope<'scope, 'env>, usize) -> Result<ResolverPool<'scope>, String>,
{
    let DriveParallelJob {
        store,
        root,
        files,
        options,
        batch_size,
        fan_out_from,
    } = job;
    let _tests = ::store::FileReads::test_scope(store)?;
    let ctx = StoreContext::new(store, root);
    let imports = JsImportResolver::new();
    let resolver = ReferenceResolver::new(&ctx).with_imports(&imports);
    let total = run_total(
        files,
        |files| store.pending_references_in_files_count(files),
        || store.pending_references_count(),
    )?;
    let mut reported = 0;
    let mut report = |n: usize| {
        if n > reported {
            reported = n;
            progress(n)
        } else {
            ControlFlow::Continue(())
        }
    };
    let (mut out, stopped) = std::thread::scope(|scope| {
        let mut start = |workers| start(scope, workers);
        let mut run = ParallelRun {
            store,
            files,
            ctx: &ctx,
            resolver: &resolver,
            options,
            fan_out_from,
            total,
            start: &mut start,
            pool_start: PoolStart::NotTried,
            pool: None,
            sequential_time: Duration::ZERO,
            sequential_refs: 0,
            batches_since_idle: 0,
            out: StoreResolution::default(),
            progress: &mut report,
        };
        if pool_up_front(options, total, files) {
            run.start_pool(options.workers);
        }
        let interrupted = run.run_phase(false, batch_size)?.is_break()
            || run.run_phase(true, batch_size)?.is_break();
        let stopped = interrupted && !run.pending_after(0, 1, None)?.is_empty();
        Ok::<_, StoreError>((ParallelResolution { run: run.out, pool: run.pool_start }, stopped))
    })?;
    out.run.stopped = stopped;
    out.run.counts = store.counts()?;
    Ok(out)
}

use std::ops::ControlFlow;
use std::path::Path;

use super::drive_parallel::drive_parallel;
use super::resolve_store_references_parallel::FAN_OUT_FROM;
use super::resolver_pool::ResolverPool;
use super::{ParallelResolution, ParallelResolve};
use ::resolve_base::store_context::ContextReads;
use ::store::{Store, StoreError};

pub fn resolve_store_references_parallel_over<R, O>(
    store: &Store,
    open: O,
    root: &Path,
    options: ParallelResolve,
    batch_size: usize,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<ParallelResolution, StoreError>
where
    O: Fn() -> Result<R, StoreError> + Send + Sync + Clone,
    R: ContextReads,
{
    drive_parallel(
        store,
        root,
        options,
        batch_size,
        FAN_OUT_FROM,
        |scope, workers, tests| ResolverPool::start(scope, open.clone(), root, workers, tests),
        progress,
    )
}

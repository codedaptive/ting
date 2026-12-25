use std::ops::ControlFlow;
use std::path::Path;

use super::drive_parallel::drive_parallel;
use super::drive_parallel_job::DriveParallelJob;
use super::resolve_store_references_parallel::FAN_OUT_FROM;
use super::resolver_pool::ResolverPool;
use super::{ParallelResolution, ParallelResolve};
use ::resolve_base::store_context::ContextReads;
use ::store::{Store, StoreError};

pub fn resolve_store_references_in_files_parallel_over<R, O>(
    store: &Store,
    open: O,
    root: &Path,
    files: &[String],
    options: ParallelResolve,
    batch_size: usize,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<ParallelResolution, StoreError>
where
    O: Fn() -> Result<R, StoreError> + Send + Sync + Clone,
    R: ContextReads,
{
    drive_parallel(
        DriveParallelJob {
            store,
            root,
            files: Some(files),
            options,
            batch_size,
            fan_out_from: FAN_OUT_FROM,
        },
        |scope, workers| ResolverPool::start(scope, open.clone(), root, workers),
        progress,
    )
}

use std::ops::ControlFlow;
use std::path::Path;

use super::drive_parallel::drive_parallel;
use super::resolve_store_references_parallel::FAN_OUT_FROM;
use super::resolver_pool::ResolverPool;
use super::{ParallelResolve, StoreResolution};
use ::store::{Store, StoreError};

pub fn resolve_store_references_in_files_parallel(
    store: &Store,
    root: &Path,
    files: &[String],
    options: ParallelResolve,
    batch_size: usize,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<StoreResolution, StoreError> {
    drive_parallel(
        super::drive_parallel_job::DriveParallelJob {
            store,
            root,
            files: Some(files),
            options,
            batch_size,
            fan_out_from: FAN_OUT_FROM,
        },
        |scope, workers| {
            let db = store.path();
            ResolverPool::start(scope, move || Store::open_reader(db), root, workers)
        },
        progress,
    )
}

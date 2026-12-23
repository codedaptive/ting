use std::ops::ControlFlow;
use std::path::Path;

use super::drive_parallel::drive_parallel;
use super::resolver_pool::ResolverPool;
use super::{ParallelResolve, StoreResolution};
use ::store::Store;
use ::store::StoreError;

const FAN_OUT_FROM: usize = 1_000;

pub fn resolve_store_references_parallel(
    store: &Store,
    root: &Path,
    options: ParallelResolve,
    batch_size: usize,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<StoreResolution, StoreError> {
    drive_parallel(
        store,
        root,
        options,
        batch_size,
        FAN_OUT_FROM,
        |scope, workers| {
            let db = store.path();
            ResolverPool::start(scope, move || Store::open_reader(db), root, workers)
        },
        progress,
    )
}

use std::ops::ControlFlow;
use std::path::Path;

use super::resolve_store_references_parallel_over::resolve_store_references_parallel_over;
use super::{ParallelResolve, StoreResolution};
use ::store::{Store, StoreError};

pub(super) const FAN_OUT_FROM: usize = 1_000;

pub fn resolve_store_references_parallel(
    store: &Store,
    root: &Path,
    options: ParallelResolve,
    batch_size: usize,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<StoreResolution, StoreError> {
    let db = store.path();
    resolve_store_references_parallel_over(store, move || Store::open_reader(db), root, options, batch_size, progress)
        .map(|o| o.run)
}

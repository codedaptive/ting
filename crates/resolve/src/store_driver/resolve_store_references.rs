use std::ops::ControlFlow;

use super::{resolve_store_references_with_progress, StoreResolution};
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;
use ::store::StoreError;

pub fn resolve_store_references(
    store: &Store,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    batch_size: usize,
) -> Result<StoreResolution, StoreError> {
    resolve_store_references_with_progress(store, ctx, imports, batch_size, &mut |_| ControlFlow::Continue(()))
}

use std::ops::ControlFlow;

use super::drive_phases::drive_phases;
use super::persist_batch::persist_batch;
use super::StoreResolution;
use ::resolve_base::driver::ImportStrategy;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;
use ::store::StoreError;

pub fn resolve_store_references_in_files_with_progress(
    store: &Store,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    files: &[String],
    batch_size: usize,
    progress: &mut dyn FnMut(usize) -> ControlFlow<()>,
) -> Result<StoreResolution, StoreError> {
    let _tests = ::store::FileReads::test_scope(store)?;
    let resolver = match imports {
        Some(imports) => ReferenceResolver::new(ctx).with_imports(imports),
        None => ReferenceResolver::new(ctx),
    };
    let mut out = StoreResolution::default();
    let flow = drive_phases(
        batch_size,
        &mut |after, limit, prerequisites| {
            store.pending_references_in_files_after(files, after, limit, Some(prerequisites))
        },
        &mut |batch| {
            if persist_batch(store, ctx, &resolver, batch, &mut out, progress)?.is_break() {
                return Ok(ControlFlow::Break(()));
            }
            Ok(progress(out.stats.total))
        },
    )?;
    out.stopped = flow.is_break() && !store.pending_references_in_files_after(files, 0, 1, None)?.is_empty();
    out.counts = store.counts()?;
    Ok(out)
}

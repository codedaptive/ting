//! `resolve_store_references_with_progress`: `resolve_store_references`, reporting as it goes.

use super::drive_phases::drive_phases;
use super::persist_batch::persist_batch;
use super::StoreResolution;
use ::resolve_base::driver::ImportStrategy;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;
use ::store::StoreError;

/// `resolve_store_references`, with `progress` called with the number of references tried so far in the run (both
/// phases together), so a build can report its `Resolving` phase as it goes (the fork's `resolveAndPersistBatched`
/// `onProgress`). It is called from inside a batch, at every 100th reference tried and strictly below the batch's
/// end, and after each persisted batch; the counts strictly rise, and the last report of each batch comes after its
/// writes.
///
/// Errors: the first store error, after the batches before it were persisted and reported.
pub fn resolve_store_references_with_progress(
    store: &Store,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    batch_size: usize,
    progress: &mut dyn FnMut(usize),
) -> Result<StoreResolution, StoreError> {
    let _tests = store.test_scope()?;
    let resolver = match imports {
        Some(imports) => ReferenceResolver::new(ctx).with_imports(imports),
        None => ReferenceResolver::new(ctx),
    };
    let mut out = StoreResolution::default();
    drive_phases(
        batch_size,
        &mut |after, limit, prerequisites| {
            store.pending_references_after(after, limit, Some(prerequisites))
        },
        &mut |batch| {
            persist_batch(store, ctx, &resolver, batch, &mut out, &mut *progress)?;
            progress(out.stats.total);
            Ok(())
        },
    )?;
    out.counts = store.counts()?;
    Ok(out)
}

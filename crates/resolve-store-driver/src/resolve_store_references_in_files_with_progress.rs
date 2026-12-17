//! `resolve_store_references_in_files_with_progress`: `resolve_store_references_with_progress`, limited to the
//! pending references of a set of files.

use crate::drive_phases::drive_phases;
use crate::persist_batch::persist_batch;
use resolve_store_results::StoreResolution;
use ::resolve_base_model::driver::ImportStrategy;
use resolve_driver::ReferenceResolver;
use ::resolve_base_store::StoreContext;
use crate::ResolutionWriter;
use graph_data::GraphError;

/// `resolve_store_references_with_progress`, trying only the pending references whose `file_path` is in `files`:
/// both phases, prerequisites (imports, extends, implements) first, in batches of `batch_size` (at least 1).
/// `progress` is called with the number of references tried so far in the run: from inside a batch, at every 100th
/// reference tried and strictly below the batch's end, and after each persisted batch; the counts strictly rise,
/// and the last report of each batch comes after its writes. The result's `counts` are the whole store's counts,
/// not only those of `files`. Empty `files` tries nothing.
///
/// Errors: the first store error, after the batches before it were persisted and reported.
pub fn resolve_store_references_in_files_with_progress(
    store: &ResolutionWriter<'_>,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    files: &[String],
    batch_size: usize,
    progress: &mut dyn FnMut(usize),
) -> Result<StoreResolution, GraphError> {
    let resolver = match imports {
        Some(imports) => ReferenceResolver::new(ctx).with_imports(imports),
        None => ReferenceResolver::new(ctx),
    };
    let mut out = StoreResolution::default();
    drive_phases(
        batch_size,
        &mut |after, limit, prerequisites| {
            store.scope.pending_references_in_files_after(files, after, limit, Some(prerequisites))
        },
        &mut |batch| {
            persist_batch(store, ctx, &resolver, batch, &mut out, &mut *progress)?;
            progress(out.stats.total);
            Ok(())
        },
    )?;
    out.counts = store.graph.counts()?;
    Ok(out)
}

//! `resolve_store_references`: resolve every pending reference in the store and persist the outcome.

use crate::resolve_store_references_with_progress::resolve_store_references_with_progress;
use resolve_store_results::StoreResolution;
use ::resolve_base_model::driver::ImportStrategy;
use ::resolve_base_store::StoreContext;
use crate::ResolutionWriter;
use graph_data::GraphError;

/// Resolves the store's pending references over `ctx` (a `StoreContext` on the same `store`), with `imports` asked
/// first when given, and persists each batch before reading on (the fork's `resolveAndPersistBatched`, the core).
/// `resolve_store_references_with_progress` does the work, with no progress report.
///
/// Two phases, each a keyset walk of at most `batch_size` pending rows above the last row id read
/// (`pending_references_after`, the fork's `getUnresolvedReferencesBatchAfter`): first the prerequisites (`imports`,
/// `extends`, `implements`), then from row id 0 again every other kind. So every supertype edge is stored, and
/// every unresolved supertype reference is all that is left of the node's supertype rows, before a reference that
/// walks them resolves, whatever order the rows were stored in (fork #1577). Each batch: `persist_batch`, which
/// deletes the resolved rows and parks the rest, so after a completed run `counts.pending_references` is 0. A row
/// a batch removes is at or below the walk's last row id, so the walk neither skips nor repeats a row.
///
/// Errors: the first store error, after the batches before it were persisted.
pub fn resolve_store_references(
    store: &ResolutionWriter<'_>,
    ctx: &StoreContext<'_>,
    imports: Option<&dyn ImportStrategy>,
    batch_size: usize,
) -> Result<StoreResolution, GraphError> {
    resolve_store_references_with_progress(store, ctx, imports, batch_size, &mut |_| {})
}

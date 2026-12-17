//! `rebind_step`: after a sync's first resolution pass, reopen what its definition changes may bind differently.

use std::collections::HashSet;

use crate::rebind_reopen::rebind_reopen;
use crate::rebind_wanted::rebind_wanted;
use crate::resurrect_stale_resolution_edges::resurrect_stale_resolution_edges;
use index_sync::SyncRun;
use graph_data::GraphError;
use index_types::IndexResult;

/// Failed references reopened per name, and per module, past which the name or module is left out: the fork's
/// defaults for `getRetryableFailedReferences` (fork `4fdda779`, `src/db/queries.ts`:5011). They bound one sync's
/// extra resolution when a common name gains or loses a definition.
const RETRY_PER_NAME_CEILING: usize = 500;
const RETRY_PER_MODULE_CEILING: usize = 5000;

/// The fork's rebind and failed-reference reopen after a sync's first resolution pass (fork `4fdda779`,
/// `src/index.ts`:1634-1656), run when `result`'s resolution `Ran`, the sync was not cancelled and `delta`
/// (`definition_delta`) names something. With files added or modified (`changed`, the paths the sync re-extracted),
/// the per-name ceiling counts only the edges stored up to now, after the first pass (`src/index.ts`:1421);
/// otherwise every edge counts. Edges from other files into nodes of a `delta` name are turned back into pending
/// references (`resurrect_stale_resolution_edges`), and the parked references the fork retries by those names are
/// pending again: one that failed for want of a definition, or of a best match among several, can resolve once the
/// name's definitions change. This step reopens through `rebind_reopen`, which marks synthesis pending
/// (`check_synthesis`, into `pending`) when a file whose edges it reopened is one synthesis read or wrote; the
/// sync's sweep (`sweep_step`) resolves what it reopened. The parked references requeued by name return only a count, so their files are not checked
/// (the fork's rebind checks none). A store error while reopening or checking is returned.
pub fn rebind_step(
    run: &SyncRun<'_, impl graph_api::IndexRead + graph_api::IndexWrite>,
    edges: &crate::RebindEdges,
    delta: &[String],
    changed: &HashSet<String>,
    result: &IndexResult,
    pending: &mut bool,
) -> Result<(), GraphError> {
    if !rebind_wanted(result.cancelled, delta, &result.resolution) {
        return Ok(());
    }
    // Taken after the first pass and before any reopening, where the fork takes it (`src/index.ts`:1421), so the
    // edges the sweep writes for the references reopened here never count toward a name's ceiling.
    let counted_up_to = if changed.is_empty() { None } else { Some(run.store.max_edge_id()?) };
    let names: Vec<&str> = delta.iter().map(String::as_str).collect();
    rebind_reopen(
        || resurrect_stale_resolution_edges(edges, delta, changed, counted_up_to),
        run,
        pending,
        || {
            run.store
                .requeue_retryable_parked_references(&names, RETRY_PER_NAME_CEILING, RETRY_PER_MODULE_CEILING)
                .map(|_| ())
        },
    )
}

use std::collections::HashSet;

use super::rebind_reopen::rebind_reopen;
use super::rebind_wanted::rebind_wanted;
use super::resurrect_stale_resolution_edges::resurrect_stale_resolution_edges;
use super::sync_run::SyncRun;
use ::store::StoreError;
use crate::IndexResult;

pub(crate) const RETRY_PER_NAME_CEILING: usize = 500;
pub(crate) const RETRY_PER_MODULE_CEILING: usize = 5000;

pub(super) fn rebind_step(
    run: &SyncRun,
    delta: &[String],
    changed: &HashSet<String>,
    result: &IndexResult,
    pending: &mut bool,
    stopped: &dyn Fn() -> bool,
) -> Result<(), StoreError> {
    if !rebind_wanted(result.cancelled, delta, &result.resolution) {
        return Ok(());
    }
    let counted_up_to = if changed.is_empty() { None } else { Some(run.store.max_edge_id()?) };
    let names: Vec<&str> = delta.iter().map(String::as_str).collect();
    rebind_reopen(
        || resurrect_stale_resolution_edges(run.store, delta, changed, counted_up_to),
        run,
        pending,
        stopped,
        || {
            run.store
                .requeue_retryable_parked_references(&names, RETRY_PER_NAME_CEILING, RETRY_PER_MODULE_CEILING)
                .map(|_| ())
        },
    )
}

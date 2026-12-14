//! `sweep_step`: after a sync's first resolution pass and rebind, resolve every reference still pending.

use crate::summed_resolution::summed_resolution;
use graph_api::CountReads;
use index_data::IndexProgress;
use index_types::IndexResult;
use index_types::ResolutionOutcome;

/// The fork's orphan sweep (fork `4fdda779`, `src/index.ts`:1733-1777): when the store still holds pending
/// references (`Store::counts`), `resolve_scoped_step` runs over every one of them: the ones `module_config_step` and
/// `rebind_step` reopened and any an earlier run left pending. Its counts are added into the first pass's
/// (`summed_resolution`: `counts` are the sweep's) and its time into `resolve_ms`; a sweep whose outcome is not `Ran` becomes the sync's outcome. A store
/// error reading the counts, or during the sweep, makes the outcome `Failed`. With nothing pending it does nothing.
///
/// Unlike the fork, it runs only after a first pass that `Ran` and a sync that was not cancelled: a sync that wrote,
/// removed and reopened nothing, was cancelled or has resolution off does not resolve (`run_sync`'s `NOTHING_CHANGED`).
pub fn sweep_step(
    graph: &dyn CountReads,
    result: &mut IndexResult,
    progress: &mut dyn FnMut(&IndexProgress),
    resolve: impl FnOnce(&mut IndexResult, &mut dyn FnMut(&IndexProgress)) -> ResolutionOutcome,
) {
    if result.cancelled || !matches!(result.resolution, ResolutionOutcome::Ran(_)) {
        return;
    }
    match graph.counts() {
        Err(err) => result.resolution = ResolutionOutcome::Failed { error: err.to_string() },
        Ok(counts) if counts.pending_references == 0 => {}
        Ok(_) => {
            let first_ms = result.timings.resolve_ms;
            let second = resolve(result, progress);
            result.timings.resolve_ms += first_ms;
            result.resolution = match (&result.resolution, second) {
                (ResolutionOutcome::Ran(first), ResolutionOutcome::Ran(second)) => {
                    ResolutionOutcome::Ran(summed_resolution(first, second))
                }
                (_, other) => other,
            };
        }
    }
}

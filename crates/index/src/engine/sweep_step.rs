//! `sweep_step`: after a sync's first resolution pass and rebind, resolve every reference still pending.

use super::summed_resolution::summed_resolution;
use super::sync_run::SyncRun;
use crate::resolve_step;
use crate::IndexProgress;
use crate::IndexResult;
use crate::ResolutionOutcome;

pub(super) fn sweep_step(run: &SyncRun, result: &mut IndexResult, progress: &mut dyn FnMut(&IndexProgress)) {
    if result.cancelled || !matches!(result.resolution, ResolutionOutcome::Ran(_)) {
        return;
    }
    match run.store.pending_references_count() {
        Err(err) => result.resolution = ResolutionOutcome::Failed { error: err.to_string() },
        Ok(0) => {}
        Ok(_) => {
            let first_ms = result.timings.resolve_ms;
            let second = resolve_step(run.store, run.root, run.options, result, progress);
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

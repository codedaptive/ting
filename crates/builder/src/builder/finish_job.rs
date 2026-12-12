use std::path::Path;

use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::service_state::ServiceState;
use crate::JobKind;
use crate::QueuedJob;

pub(super) fn finish_job(state: &mut ServiceState, job: &QueuedJob, outcome: JobOutcome) -> Vec<String> {
    let mut notes = Vec::new();
    let retry = match &outcome {
        Ok(_) => {
            if let Err(e) = state.queue.complete(&job.id) {
                notes.push(format!("builder queue: {e}"));
            }
            None
        }
        Err(error) => state.queue.fail(&job.id, error).unwrap_or_else(|e| {
            notes.push(format!("builder queue: {e}"));
            None
        }),
    };
    if job.kind == JobKind::CatchUp && retry.is_none() {
        if let Some(hold) = state.holds.get_mut(&HoldKey::of(Path::new(&job.root), job.folder.as_deref())) {
            hold.caught_up = outcome.is_ok();
            hold.catch_up_owed = outcome.is_err();
        }
        if let Err(error) = &outcome {
            notes.push(format!("Catch-up sync failed for {}: {}", job.root, error.message()));
        }
    }
    let waiting = state.waiters.get(&job.id).copied();
    if let (Some(retry), Some(count)) = (retry, waiting) {
        *state.waiters.entry(retry.clone()).or_default() += count;
        state.retries.insert(job.id.clone(), retry);
    } else if waiting.is_some() {
        state.outcomes.insert(job.id.clone(), outcome);
    } else {
        state.maintenance.remove(&job.id);
        state.builds.remove(&job.id);
    }
    for root in std::iter::once(&job.root).chain(&job.also_roots) {
        if let Some(hold) = state.holds.get_mut(&HoldKey::of(Path::new(root), job.folder.as_deref())) {
            hold.idle_since_ms = None;
        }
    }
    notes
}

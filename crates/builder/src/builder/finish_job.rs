use std::path::Path;

use super::catch_up_owed_after::catch_up_owed_after;
use crate::folder::is_absent;
use super::finish_action::FinishRoute;
use super::finish_route::finish_route;
use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::service_state::ServiceState;
use crate::JobKind;
use crate::QueuedJob;

use watch_sync::WatchSyncError;

pub(super) fn finish_job(
    state: &mut ServiceState,
    job: &QueuedJob,
    outcome: JobOutcome,
    stopped: Option<&str>,
) -> Vec<String> {
    let mut notes = Vec::new();
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    if job.kind.needs_root() && is_absent(Path::new(&job.root)) {
        state.gone_roots.insert(job.root.clone());
    }
    let cancelled = state.cancelled(&job.id);
    state.cancellations.remove(&job.id);
    match finish_route(stopped.is_some(), cancelled, state.base_moving.contains(&key), job.kind) {
        FinishRoute::Deadline => {
            state.base_moving.remove(&key);
            super::cancel_index_jobs::settle(state, job);
        }
        FinishRoute::Cancelled => {
            if let Err(error) = state.queue.complete(&job.id) {
                notes.push(format!("builder queue: {error}"));
            }
            state.base_moving.remove(&key);
            super::cancel_index_jobs::settle(state, job);
            return notes;
        }
        FinishRoute::Requeue => {
            if let Err(error) = state.queue.requeue(&job.id) {
                notes.push(format!("builder queue: {error}"));
            }
            return notes;
        }
        FinishRoute::Settle => {}
    }
    let files_written = outcome
        .as_ref()
        .ok()
        .and_then(|result| result.as_ref())
        .map_or(0, |result| result.extraction.files_indexed);
    let outcome = stopped.map_or(outcome, |reason| Err(WatchSyncError::Failed(reason.to_owned())));
    settle_outcome(state, job, &key, outcome, stopped.is_some(), files_written, &mut notes);
    notes
}

fn settle_outcome(
    state: &mut ServiceState,
    job: &QueuedJob,
    key: &HoldKey,
    outcome: JobOutcome,
    stopped: bool,
    files_written: usize,
    notes: &mut Vec<String>,
) {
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
        if let Some(hold) = state.holds.get_mut(key) {
            hold.caught_up = outcome.is_ok();
            hold.catch_up_owed = catch_up_owed_after(outcome.is_err(), stopped, files_written);
            hold.catch_up_failed_over = if hold.catch_up_owed { hold.catch_up_over } else { None };
        }
        if let Err(error) = &outcome {
            notes.push(format!("Catch-up sync failed for {}: {}", job.root, error.message()));
        }
    }
    if let (true, Some(next)) = (state.rebuild_jobs.remove(&job.id), &retry) {
        state.rebuild_jobs.insert(next.clone());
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
}

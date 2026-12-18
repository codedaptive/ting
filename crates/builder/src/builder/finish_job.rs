use super::hold_key::HoldKey;
use super::job_outcome::JobOutcome;
use super::service_state::ServiceState;
use crate::JobKind;
use crate::QueuedJob;

pub(super) fn finish_job(state: &mut ServiceState, job: &QueuedJob, outcome: JobOutcome) -> Vec<String> {
    let mut notes = Vec::new();
    let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
    if state.cancellations.remove(&job.id).is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Acquire)) {
        if let Err(error) = state.queue.complete(&job.id) {
            notes.push(format!("builder queue: {error}"));
        }
        state.base_moving.remove(&key);
        super::cancel_index_jobs::settle(state, job);
        return notes;
    }
    if job.kind != JobKind::Open && state.base_moving.contains(&key) {
        if let Err(error) = state.queue.requeue(&job.id) {
            notes.push(format!("builder queue: {error}"));
        }
        return notes;
    }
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
        if let Some(hold) = state.holds.get_mut(&key) {
            hold.caught_up = outcome.is_ok();
            hold.catch_up_owed = outcome.is_err();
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
    notes
}

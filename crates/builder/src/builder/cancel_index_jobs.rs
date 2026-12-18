use std::path::Path;
use std::sync::atomic::Ordering;

use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use crate::folder::release_writer_lock_in;
use crate::{JobKind, QueuedJob};
use host_lock::writer::REBUILD_LOCK_FILE;
use watch_sync::WatchSyncError;

pub(super) fn cancel_index_jobs(state: &mut ServiceState, key: &HoldKey) -> Vec<String> {
    let queue = state.queue.state();
    let matches = |job: &QueuedJob| job.root == key.root && job.folder == key.folder;
    for job in queue.running.into_iter().filter(matches) {
        if let Some(cancel) = state.cancellations.get(&job.id) {
            cancel.store(true, Ordering::Release);
            if let Some(clock) = state.job_clocks.get_mut(&job.id) {
                clock.stop = None;
            }
        }
    }
    if !state.explicit_builds.contains(key) {
        state.building.remove(key);
    }
    state.base_moving.remove(key);
    state.failed_builds.remove(key);
    if let Some(hold) = state.holds.get_mut(key) {
        hold.catch_up_owed = false;
        if !hold.closed && (hold.owner || hold.phase == super::hold_phase::HoldPhase::Opening) {
            hold.generation = state.next_generation;
            state.next_generation += 1;
        }
    }
    let mut notes = Vec::new();
    for job in queue.waiting.into_iter().filter(matches) {
        if let Err(error) = state.queue.cancel_waiting(&job.id) {
            notes.push(format!("builder queue: {error}"));
        }
        settle(state, &job);
    }
    notes
}

pub(super) fn settle(state: &mut ServiceState, job: &QueuedJob) {
    let id = &job.id;
    if matches!(job.kind, JobKind::ColdBuild | JobKind::Seed) {
        let key = HoldKey { root: job.root.clone(), folder: job.folder.clone() };
        if job.kind.is_cold() {
            release_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), REBUILD_LOCK_FILE);
        }
        state.plain_cold_builds.remove(&key);
        state.explicit_builds.remove(&key);
        let handed = matches!(state.job_starts.get(id), Some(super::job_start::JobStart::Handed(_)));
        if !handed && (job.kind == JobKind::Seed || !state.progress_requests.contains_key(id)) {
            state.building.remove(&key);
        }
        state.failed_builds.remove(&key);
        state.seed_fallbacks.remove(id);
        state.rebuild_jobs.remove(id);
        if !handed {
            state.job_starts.remove(id);
        }
        state.builds.remove(id);
    }
    state.maintenance.remove(id);
    if state.waiters.contains_key(id) {
        let error = WatchSyncError::NotHeld(format!("{} was replaced by an overlay registration", job.root));
        state.outcomes.insert(id.clone(), Err(error));
    }
}

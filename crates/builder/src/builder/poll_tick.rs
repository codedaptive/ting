use std::path::Path;
use std::time::Instant;

use super::drop_gone_roots::drop_gone_roots;
use super::freshness_of::freshness_of;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::note_gone_root::note_gone_root;
use super::release_hold::release_hold;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::BuilderFreshness;
use crate::folder::{index_folder, is_rebuild_in_progress_in, read_writer_lock_in};
use crate::{BuilderQueue, JobKind};
use ::host_lock::lockfile::is_process_alive;
use ::host_lock::writer::WRITER_LOCK_FILE;
use ::store::location::database_path_in;

pub(super) fn poll_tick(shared: &ServiceShared, now: Instant) -> Vec<(BuilderFreshness, Option<String>)> {
    let own_retry = shared.options.timing.own_retry;
    let mut state = shared.lock();
    let mut pushes = Vec::new();
    let mut opens = Vec::new();
    let mut releases = Vec::new();
    let ServiceState { holds, queue, layer_builds_owed, gone_roots, .. } = &mut *state;
    for (key, hold) in holds.iter_mut().filter(|(_, hold)| !hold.closed) {
        let awaits_writer = matches!(hold.phase, HoldPhase::Foreign { .. }) && layer_builds_owed.contains(key);
        if matches!(hold.phase, HoldPhase::Failed(_)) || (missing_index(queue, key) && !awaits_writer) {
            note_gone_root(gone_roots, &key.root);
            releases.push((key.clone(), hold.generation));
            continue;
        }
        match hold.phase {
            HoldPhase::Opening | HoldPhase::Failed(_) => continue,
            HoldPhase::Foreign { next_try } if now >= next_try => {
                if is_rebuild_in_progress_in(Path::new(&key.root), key.folder.as_deref()) || other_writer_lives(key) {
                    hold.phase = HoldPhase::Foreign { next_try: now + own_retry };
                } else {
                    hold.phase = HoldPhase::Opening;
                    hold.waits_for = None;
                    hold.caught_up = false;
                    opens.push(key.clone());
                    continue;
                }
            }
            HoldPhase::Held | HoldPhase::Foreign { .. } => {}
        }
        let fresh = freshness_of(&key.root, hold);
        if hold.last_pushed.as_ref() != Some(&fresh) {
            hold.last_pushed = Some(fresh.clone());
            pushes.push((fresh, key.folder.clone()));
        }
    }
    let failed = retry_opens(&mut state, opens, now + own_retry);
    drop(state);
    shared.notify();
    for (key, generation) in releases {
        if shared.lock().hold_mut(&key, generation).is_some() {
            release_hold(shared, &key, true);
        }
    }
    drop(drop_gone_roots(shared, shared.lock()));
    failed.iter().for_each(|line| shared.log(line));
    pushes
}

fn missing_index(queue: &BuilderQueue, key: &HoldKey) -> bool {
    let root = Path::new(&key.root);
    if database_path_in(root, index_folder(key.folder.as_deref()).as_deref()).is_file() {
        return false;
    }
    let job = queue.find_queued(|job| {
        job.root == key.root && job.folder == key.folder
            && matches!(job.kind, JobKind::Open | JobKind::CatchUp | JobKind::ColdBuild)
    });
    job.is_none()
}

fn retry_opens(state: &mut ServiceState, opens: Vec<HoldKey>, next_try: Instant) -> Vec<String> {
    let mut failed = Vec::new();
    for key in opens {
        if let Err(e) = state.queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]) {
            failed.push(format!("could not take over {}: {e}", key.root));
            if let Some(hold) = state.holds.get_mut(&key) {
                hold.phase = HoldPhase::Foreign { next_try };
                hold.caught_up = true;
            }
        }
    }
    failed
}

fn other_writer_lives(key: &HoldKey) -> bool {
    read_writer_lock_in(Path::new(&key.root), key.folder.as_deref(), WRITER_LOCK_FILE)
        .is_some_and(|holder| holder.pid != std::process::id() && is_process_alive(holder.pid))
}

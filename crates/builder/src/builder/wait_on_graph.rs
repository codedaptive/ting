use std::collections::HashMap;
use std::path::Path;

use super::base_wait::Wait;
use super::graph_need::GraphNeed;
use super::hold::Hold;
use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::opens_hold::opens_hold;
use super::service_state::ServiceState;
use super::OverCeiling;
use crate::folder::release_writer_lock_in;
use crate::{JobKind, QueuedJob};
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::watch_sync::WatchSyncError;

pub(super) fn wait_on_graph(
    state: &mut ServiceState,
    key: &HoldKey,
    need: Option<GraphNeed>,
) -> (Result<Wait, String>, bool) {
    let problem = current_problem(state, key, need.as_ref());
    let wait = queue_graph(state, key, need);
    let problem = match &wait {
        Err(error) => {
            if let Some(levels) = (state.queue.depth)(Path::new(&key.root)) {
                return withdraw_layer(state, key, levels);
            }
            Some(format!("could not queue the preparation of its graph: {error}"))
        }
        Ok(_) => problem,
    };
    let released = problem.is_some_and(|problem| release_build_callers(state, key, &problem));
    (wait, released)
}

fn queue_graph(state: &mut ServiceState, key: &HoldKey, need: Option<GraphNeed>) -> Result<Wait, String> {
    let need = match need {
        None | Some(GraphNeed::Unread(_)) => return Ok(Wait::Blocked),
        Some(need) => need,
    };
    let layer_job = state.queue.find_waiting(|job| opens_hold(job, key)).map(|job| job.id.clone());
    let GraphNeed::Prepare(target, from_nothing) = need else {
        state.graph_waits.remove(key);
        if let Some(id) = &layer_job {
            state.queue.drop_graph_need(id);
        }
        return Ok(Wait::Ready);
    };
    let graph = target.key();
    let queue = !state.graph_failed.contains(&graph) && state.queue.graph_job(&graph).is_none();
    if queue {
        state.queue.enqueue_graph(&target, from_nothing, &key.root).map_err(|error| error.to_string())?;
    }
    if let Some(id) = &layer_job {
        state.queue.need_graph(id, graph.clone());
    }
    state.graph_waits.insert(key.clone(), graph);
    Ok(if queue { Wait::Queued } else { Wait::Blocked })
}

fn current_problem(state: &ServiceState, key: &HoldKey, need: Option<&GraphNeed>) -> Option<String> {
    let graph = match need {
        Some(GraphNeed::Prepare(target, _)) => Some(target.key()),
        _ => state.graph_waits.get(key).cloned(),
    };
    let failed = graph.as_ref().is_some_and(|graph| state.graph_failed.contains(graph));
    let active = graph.as_ref().is_some_and(|graph| state.queue.graph_job(graph).is_some());
    graph_problem(need, failed, active)
}

fn graph_problem(need: Option<&GraphNeed>, failed: bool, active: bool) -> Option<String> {
    match need {
        Some(GraphNeed::Unread(reason)) => Some(reason.clone()),
        None | Some(GraphNeed::Prepare(..)) if failed && !active => {
            Some("the preparation of its graph failed".into())
        }
        _ => None,
    }
}

fn release_build_callers(state: &mut ServiceState, key: &HoldKey, problem: &str) -> bool {
    let message = format!("the build of {} is queued and waits on its graph: {problem}", key.root);
    let mut released = false;
    for job in state.queue.state().waiting.into_iter().filter(|job| opens_hold(job, key)) {
        if state.waiters.contains_key(&job.id) {
            release_build(state, key, &job, false);
            released |= state.outcomes.insert(job.id, Err(WatchSyncError::NotHeld(message.clone()))).is_none();
        }
    }
    released
}

fn release_build(state: &mut ServiceState, key: &HoldKey, job: &QueuedJob, withdrawn: bool) {
    if job.kind != JobKind::ColdBuild {
        return;
    }
    let explicit = state.explicit_builds.remove(key);
    let caller_finishes = withdrawn && explicit && state.progress_requests.contains_key(&job.id);
    let root = Path::new(&key.root);
    if explicit && state.rebuild_jobs.contains(&job.id) {
        release_writer_lock_in(root, key.folder.as_deref(), REBUILD_LOCK_FILE);
    }
    if explicit && !caller_finishes {
        release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    }
    if withdrawn {
        state.rebuild_jobs.remove(&job.id);
        state.queue_places.remove(&job.id);
        state.progress_requests.remove(&job.id);
        state.plain_cold_builds.remove(key);
        if !caller_finishes {
            state.building.remove(key);
        }
    }
}

pub(super) fn withdraw_layer(
    state: &mut ServiceState,
    key: &HoldKey,
    levels: usize,
) -> (Result<Wait, String>, bool) {
    let message = OverCeiling { root: key.root.clone(), levels }.message();
    let mut error = message.clone();
    state.graph_waits.remove(key);
    state.layer_builds_owed.remove(key);
    for job in state.queue.state().waiting.into_iter().filter(|job| opens_hold(job, key)) {
        if let Err(reason) = state.queue.withdraw(&job.id) {
            error = format!("{message}: {reason}");
        }
        if state.waiters.contains_key(&job.id) {
            state.outcomes.insert(job.id.clone(), Err(WatchSyncError::Failed(message.clone())));
        }
        if job.kind == JobKind::ColdBuild {
            release_build(state, key, &job, true);
        } else {
            withdraw_open(&mut state.holds, key, &message);
        }
    }
    (Err(error), true)
}

fn withdraw_open(holds: &mut HashMap<HoldKey, Hold>, key: &HoldKey, message: &str) {
    let Some(hold) = holds.get_mut(key).filter(|hold| hold.phase == HoldPhase::Opening) else {
        return;
    };
    if hold.waiters == 0 {
        holds.remove(key);
    } else {
        hold.phase = HoldPhase::Failed(message.to_owned());
    }
}

#[cfg(test)]
#[path = "wait_on_graph_tests.rs"]
mod tests;

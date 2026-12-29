use std::path::Path;

use super::base_wait::Wait;
use super::graph_need::GraphNeed;
use super::hold_key::HoldKey;
use super::service_state::ServiceState;
use super::JobEvent;
use crate::folder::release_writer_lock_in;
use crate::JobKind;
use ::host_lock::writer::{REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::watch_sync::WatchSyncError;

pub(super) fn wait_on_graph(
    state: &mut ServiceState,
    key: &HoldKey,
    need: Option<GraphNeed>,
    now_ms: u64,
) -> (Result<Wait, String>, bool, Option<JobEvent>) {
    let preparing = matches!(need, Some(GraphNeed::Prepare(..)));
    let problem = current_problem(state, key, need.as_ref());
    let wait = queue_graph(state, key, need);
    let problem = match &wait {
        Err(error) => Some(format!("could not queue the preparation of its graph: {error}")),
        Ok(_) => problem,
    };
    let released = problem.is_some_and(|problem| release_build_callers(state, key, &problem));
    let ended = if released || matches!(wait, Ok(Wait::Ready)) {
        state.call_waits.remove(key).map(|(started_ms, queued, job)| JobEvent::CallWait {
            root: key.root.clone(),
            queued,
            job,
            waited_ms: now_ms.saturating_sub(started_ms),
        })
    } else {
        if let (true, Ok(wait)) = (preparing, &wait) {
            let job = state.graph_waits.get(key).and_then(|graph| state.queue.graph_job(graph));
            state.call_waits.entry(key.clone()).or_insert((now_ms, matches!(wait, Wait::Queued), job));
        }
        None
    };
    (wait, released, ended)
}

fn queue_graph(state: &mut ServiceState, key: &HoldKey, need: Option<GraphNeed>) -> Result<Wait, String> {
    let need = match need {
        None | Some(GraphNeed::Unread(_)) => return Ok(Wait::Blocked),
        Some(need) => need,
    };
    let layer_job = state
        .queue
        .find_waiting(|job| {
            job.root == key.root && job.folder == key.folder && matches!(job.kind, JobKind::Open | JobKind::ColdBuild)
        })
        .map(|job| job.id.clone());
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
    let ids: Vec<String> = state
        .queue
        .state()
        .waiting
        .into_iter()
        .filter(|job| {
            job.root == key.root && job.folder == key.folder && matches!(job.kind, JobKind::Open | JobKind::ColdBuild)
        })
        .map(|job| job.id)
        .filter(|id| state.waiters.contains_key(id))
        .collect();
    if ids.is_empty() {
        return false;
    }
    if state.explicit_builds.remove(key) {
        let root = Path::new(&key.root);
        if ids.iter().any(|id| state.rebuild_jobs.contains(id)) {
            release_writer_lock_in(root, key.folder.as_deref(), REBUILD_LOCK_FILE);
        }
        release_writer_lock_in(root, key.folder.as_deref(), WRITER_LOCK_FILE);
    }
    let message = format!("the build of {} is queued and waits on its graph: {problem}", key.root);
    let failure = WatchSyncError::Failed(message);
    let mut released = false;
    for id in ids {
        released |= state.outcomes.insert(id, Err(failure.clone())).is_none();
    }
    released
}

#[cfg(test)]
#[path = "wait_on_graph_tests.rs"]
mod tests;

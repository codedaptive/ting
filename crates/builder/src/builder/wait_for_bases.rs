use std::path::Path;
use std::sync::Arc;

use super::base_wait::Wait;
use super::graph_need::GraphNeed;
use super::hold_key::HoldKey;
use super::layer_graph_wait::layer_graph_wait;
use super::needed_graph::needed_graph;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::wait_for_jobs::wait_for_jobs;
use super::wait_on_graph::{wait_on_graph, withdraw_layer};
use super::JobEvent;
use crate::Runner;
use ::shared::git::default_vcs;

pub(super) fn wait_for_bases<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    runner: &Runner,
) -> (StateGuard<'a>, bool) {
    let layers = state.queue.waiting_layers(runner);
    let Some((root, folder)) = layers.first() else {
        return (state, true);
    };
    let key = HoldKey { root: root.clone(), folder: folder.clone() };
    let waiting = waiting_on_graph(&state, &key);
    let depth = state.queue.depth.clone();
    drop(state);
    let root = Path::new(root);
    let before = depth(root);
    let need = needed_graph(before, waiting, || layer_graph_wait(shared, &default_vcs(), root, folder.as_deref()));
    let current = depth(root);
    let Some(mut state) = shared.try_lock_state() else {
        return (shared.lock(), false);
    };
    if state.stopping || state.queue.waiting_layers(runner) != layers || !Arc::ptr_eq(&depth, &state.queue.depth) {
        return (state, false);
    }
    let preparing = matches!(need, Some(GraphNeed::Prepare(..)));
    let outcome = match current {
        Some(levels) => withdraw_layer(&mut state, &key, levels),
        None if before.is_some() || waiting != waiting_on_graph(&state, &key) => return (state, false),
        None => wait_on_graph(&mut state, &key, need),
    };
    let ended = track_call_wait(&mut state, &key, preparing, &outcome, shared.options.clock.now_ms());
    settle_wait(shared, state, runner, outcome, ended)
}

fn track_call_wait(
    state: &mut ServiceState,
    key: &HoldKey,
    preparing: bool,
    (wait, released): &(Result<Wait, String>, bool),
    now_ms: u64,
) -> Option<JobEvent> {
    if *released || matches!(wait, Ok(Wait::Ready)) {
        return state.call_waits.remove(key).map(|(started_ms, queued, job)| JobEvent::CallWait {
            root: key.root.clone(),
            queued,
            job,
            waited_ms: now_ms.saturating_sub(started_ms),
        });
    }
    if let (true, Ok(wait)) = (preparing, wait) {
        let job = state.graph_waits.get(key).and_then(|graph| state.queue.graph_job(graph));
        state.call_waits.entry(key.clone()).or_insert((now_ms, matches!(wait, Wait::Queued), job));
    }
    None
}

fn settle_wait<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    runner: &Runner,
    (wait, released): (Result<Wait, String>, bool),
    ended: Option<JobEvent>,
) -> (StateGuard<'a>, bool) {
    if released || matches!(wait, Ok(Wait::Queued)) {
        shared.notify();
    }
    if let Some(ended) = ended {
        let prior = state.queue.waiting_layers(runner);
        drop(state);
        shared.job_line(&ended);
        wait.as_ref().err().into_iter().for_each(|error| shared.log(error));
        let next = shared.lock();
        let ready = matches!(wait, Ok(Wait::Ready)) && !next.stopping && next.queue.waiting_layers(runner) == prior;
        return (next, ready);
    }
    match wait {
        Ok(Wait::Ready) => (state, true),
        Ok(Wait::Queued | Wait::Blocked) => (wait_for_jobs(shared, state), false),
        Err(error) => {
            drop(state);
            shared.log(&error);
            let state = shared.lock();
            if state.queue.waiting_layers(runner).is_empty() {
                return (state, false);
            }
            (wait_for_jobs(shared, state), false)
        }
    }
}

fn waiting_on_graph(state: &ServiceState, key: &HoldKey) -> bool {
    state.graph_waits.get(key)
        .is_some_and(|graph| state.graph_failed.contains(graph) || state.queue.graph_job(graph).is_some())
}

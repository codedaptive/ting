use std::path::Path;

use super::base_wait::Wait;
use super::graph_need::GraphNeed;
use super::hold_key::HoldKey;
use super::layer_graph_wait::layer_graph_wait;
use super::needed_graph::needed_graph;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::wait_for_jobs::wait_for_jobs;
use super::wait_on_graph::wait_on_graph;
use crate::Runner;
use ::shared::git::default_vcs;

pub(super) fn wait_for_bases<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    runner: &Runner,
) -> (StateGuard<'a>, bool) {
    let layers = state.queue.waiting_layers(runner);
    if layers.is_empty() {
        return (state, true);
    }
    let keys: Vec<HoldKey> =
        layers.iter().map(|(root, folder)| HoldKey { root: root.clone(), folder: folder.clone() }).collect();
    let waiting: Vec<bool> = keys.iter().map(|key| waiting_on_graph(&state, key)).collect();
    let depth = state.queue.depth.clone();
    drop(state);
    let needs: Vec<Option<GraphNeed>> = keys
        .iter()
        .zip(waiting)
        .map(|(key, waiting)| {
            let root = Path::new(&key.root);
            needed_graph(depth(root), waiting, || {
                layer_graph_wait(shared, &default_vcs(), root, key.folder.as_deref())
            })
        })
        .collect();
    let mut state = shared.lock();
    if state.stopping || state.queue.waiting_layers(runner) != layers {
        return (state, false);
    }
    for (key, need) in keys.iter().zip(needs) {
        let (wait, released, ended) = wait_on_graph(&mut state, key, need, shared.options.clock.now_ms());
        if released {
            shared.notify();
        }
        if let Some(ended) = ended {
            drop(state);
            shared.job_line(&ended);
            state = shared.lock();
            if state.stopping || state.queue.waiting_layers(runner) != layers {
                return (state, false);
            }
        }
        match wait {
            Ok(Wait::Ready) => {}
            Ok(Wait::Queued) => {
                shared.notify();
                return (wait_for_jobs(shared, state), false);
            }
            Ok(Wait::Blocked) => return (wait_for_jobs(shared, state), false),
            Err(error) => {
                drop(state);
                shared.log(&error);
                return (wait_for_jobs(shared, shared.lock()), false);
            }
        }
    }
    (state, true)
}

fn waiting_on_graph(state: &ServiceState, key: &HoldKey) -> bool {
    state.graph_waits.get(key)
        .is_some_and(|graph| state.graph_failed.contains(graph) || state.queue.graph_job(graph).is_some())
}

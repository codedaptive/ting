use std::collections::HashSet;
use std::path::Path;

use super::base_wait::Wait;
use super::graph_need::GraphNeed;
use super::hold_key::HoldKey;
use super::layer_graph_wait::layer_graph_wait;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::unfinished_base::unfinished_base;
use super::wait_for_jobs::wait_for_jobs;
use super::wait_on_base::wait_on_base;
use super::wait_on_graph::wait_on_graph;
use crate::registry::{project_layer_of, ProjectKind};
use crate::Runner;
use crate::queue::BaseNeed;
use ::shared::git::default_vcs;

type Blocked = HashSet<(String, Option<String>)>;

struct Check {
    key: HoldKey,
    base: Option<String>,
    kind: Option<ProjectKind>,
    ready: bool,
    graph: Option<GraphNeed>,
}

pub(super) fn wait_for_bases<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    runner: &Runner,
) -> (StateGuard<'a>, Option<Blocked>) {
    let layers = state.queue.waiting_layers(runner);
    if layers.is_empty() {
        return (state, Some(Blocked::new()));
    }
    let waiting: Vec<bool> = layers
        .iter()
        .map(|(root, _, folder)| waiting_on_graph(&state, &HoldKey { root: root.clone(), folder: folder.clone() }))
        .collect();
    drop(state);
    let checks: Vec<Check> = layers
        .iter()
        .zip(waiting)
        .filter_map(|((root, base, folder), waiting)| check_layer(shared, root, base.as_deref(), folder.as_deref(), waiting))
        .collect();
    let mut state = shared.lock();
    if state.stopping || state.queue.waiting_layers(runner) != layers {
        return (state, None);
    }
    let mut blocked = Blocked::new();
    for Check { key, base, kind, ready, graph } in checks {
        let base = base.map(|root| HoldKey { root, folder: key.folder.clone() });
        match wait_for_layer(&mut state, key, graph, base.as_ref(), kind, ready) {
            Ok(Wait::Ready) => continue,
            Ok(Wait::Queued) => shared.notify(),
            Ok(Wait::Blocked) => {}
            Err(error) => {
                shared.notify();
                drop(state);
                shared.log(&error);
                return (shared.lock(), None);
            }
        }
        let Some(base) = base else {
            return (wait_for_jobs(shared, state), None);
        };
        blocked.insert((base.root, base.folder));
    }
    (state, Some(blocked))
}

fn wait_for_layer(
    state: &mut ServiceState,
    key: HoldKey,
    graph: Option<GraphNeed>,
    base: Option<&HoldKey>,
    kind: Option<ProjectKind>,
    ready: bool,
) -> Result<Wait, String> {
    let on_graph = wait_on_graph(state, &key, graph)?;
    let Some(base) = base else { return Ok(on_graph) };
    let on_base = wait_on_base(state, key, base, kind, ready)?;
    Ok(match (on_graph, on_base) {
        (Wait::Ready, Wait::Ready) => Wait::Ready,
        (Wait::Queued, _) | (_, Wait::Queued) => Wait::Queued,
        _ => Wait::Blocked,
    })
}

fn waiting_on_graph(state: &ServiceState, key: &HoldKey) -> bool {
    state.graph_waits.get(key)
        .is_some_and(|graph| state.graph_failed.contains(graph) || state.queue.graph_job(graph).is_some())
}

fn check_layer(
    shared: &ServiceShared,
    root: &str,
    base: Option<&str>,
    folder: Option<&str>,
    waiting: bool,
) -> Option<Check> {
    let dir = &shared.options.state_dir;
    let need = if let Some(base) = base {
        if project_layer_of(dir, Path::new(root))?.kind != ProjectKind::Overlay {
            return None;
        }
        unfinished_base(dir, &(base.to_owned(), folder.map(str::to_owned)))
    } else {
        None
    };
    let (kind, ready) = match need {
        Some(BaseNeed::Build(kind)) => (Some(kind), false),
        Some(BaseNeed::Revision) => (None, false),
        None => (None, true),
    };
    let graph = (!waiting).then(|| layer_graph_wait(shared, &default_vcs(), Path::new(root), folder));
    let key = HoldKey { root: root.to_owned(), folder: folder.map(str::to_owned) };
    Some(Check { key, base: base.map(str::to_owned), kind, ready, graph })
}

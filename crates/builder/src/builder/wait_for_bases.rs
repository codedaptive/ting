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
use super::wait_on_base::wait_on_base;
use super::wait_on_graph::wait_on_graph;
use crate::registry::{project_layer_of, ProjectKind};
use crate::Runner;
use crate::queue::BaseNeed;
use ::shared::git::default_vcs;

type Blocked = HashSet<(String, Option<String>)>;

struct Check {
    key: HoldKey,
    base: String,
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
        .filter_map(|((root, base, folder), waiting)| check_layer(shared, root, base, folder.as_deref(), waiting))
        .collect();
    let mut state = shared.lock();
    if state.stopping || state.queue.waiting_layers(runner) != layers {
        return (state, None);
    }
    let mut blocked = Blocked::new();
    for Check { key, base, kind, ready, graph } in checks {
        let base = HoldKey { root: base, folder: key.folder.clone() };
        let waits = wait_on_graph(&mut state, &key, graph).and_then(|on_graph| {
            wait_on_base(&mut state, key, &base, kind, ready).map(|on_base| [on_graph, on_base])
        });
        match waits {
            Ok([Wait::Ready, Wait::Ready]) => continue,
            Ok(waits) if waits.iter().any(|wait| matches!(wait, Wait::Queued)) => shared.notify(),
            Ok(_) => {}
            Err(error) => {
                shared.notify();
                drop(state);
                shared.log(&error);
                return (shared.lock(), None);
            }
        }
        blocked.insert((base.root, base.folder));
    }
    (state, Some(blocked))
}

fn waiting_on_graph(state: &ServiceState, key: &HoldKey) -> bool {
    state.graph_waits.get(key)
        .is_some_and(|graph| state.graph_failed.contains(graph) || state.queue.graph_job(graph).is_some())
}

fn check_layer(shared: &ServiceShared, root: &str, base: &str, folder: Option<&str>, waiting: bool) -> Option<Check> {
    let dir = &shared.options.state_dir;
    let record = project_layer_of(dir, Path::new(root))?;
    if record.kind != ProjectKind::Overlay {
        return None;
    }
    let (kind, ready) = match unfinished_base(dir, &(base.to_owned(), folder.map(str::to_owned))) {
        Some(BaseNeed::Build(kind)) => (Some(kind), false),
        Some(BaseNeed::Revision) => (None, false),
        None => (None, true),
    };
    let graph = (!waiting).then(|| layer_graph_wait(shared, &default_vcs(), Path::new(root)));
    let key = HoldKey { root: root.to_owned(), folder: folder.map(str::to_owned) };
    Some(Check { key, base: base.to_owned(), kind, ready, graph })
}

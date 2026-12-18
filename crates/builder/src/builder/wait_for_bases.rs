use std::collections::HashSet;
use std::path::Path;
use std::sync::MutexGuard;

use super::hold_key::HoldKey;
use super::queue_cold_build::enqueue_cold_build;
use super::request_base::request_base;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::unfinished_base::unfinished_base;
use crate::registry::{project_layer_of, ProjectKind};
use crate::{JobKind, Runner};

type Blocked = HashSet<(String, Option<String>)>;

pub(super) fn wait_for_bases<'a>(
    shared: &'a ServiceShared,
    state: MutexGuard<'a, ServiceState>,
    runner: &Runner,
) -> (MutexGuard<'a, ServiceState>, Option<Blocked>) {
    let waiting = |state: &ServiceState| {
        state.queue.waiting_layers(runner, |job| {
            !state.base_moving.is_empty() && state.base_moving.contains(&HoldKey {
                root: job.root.clone(), folder: job.folder.clone(),
            })
        })
    };
    let layers = waiting(&state);
    if layers.is_empty() {
        return (state, Some(Blocked::new()));
    }
    let moving = state.base_moving.clone();
    drop(state);
    let dir = &shared.options.state_dir;
    let checks: Vec<_> = layers.iter().filter_map(|(root, base, folder)| {
        let record = project_layer_of(dir, Path::new(root))?;
        if record.kind != ProjectKind::Overlay {
            return None;
        }
        let key = HoldKey { root: root.clone(), folder: folder.clone() };
        let busy = moving.contains(&key)
            && super::base_moving::base_moving(dir, Path::new(&record.base), folder.as_deref());
        let kind = if busy { None } else { unfinished_base(dir, &(base.clone(), folder.clone())) };
        Some((key, base.clone(), kind, busy))
    }).collect();
    let mut state = shared.lock();
    if state.stopping || waiting(&state) != layers {
        return (state, None);
    }
    let mut blocked = Blocked::new();
    for (key, root, kind, busy) in checks {
        if busy || state.dropping.contains(&key) {
            blocked.insert((root, key.folder));
            continue;
        }
        state.base_moving.remove(&key);
        let Some(kind) = kind else {
            state.base_requests.remove(&key);
            continue;
        };
        blocked.insert((root.clone(), key.folder.clone()));
        let base = HoldKey { root, folder: key.folder.clone() };
        let underway = state.queue.find_queued(|job| {
            job.root == base.root && job.folder == base.folder && match kind {
                ProjectKind::Overlay => job.kind == JobKind::Open,
                ProjectKind::Index => matches!(job.kind, JobKind::ColdBuild | JobKind::Seed),
            }
        }).is_some();
        let claimed = state.building.contains(&base);
        if !request_base(&mut state.base_requests, key, &base, underway, claimed) {
            continue;
        }
        let result = match kind {
            ProjectKind::Overlay => request_layer_build(&mut state, &base),
            ProjectKind::Index => enqueue_cold_build(&mut state, &base, false)
                .map(|_| ()).map_err(|error| error.message().to_owned()),
        };
        shared.notify();
        if let Err(error) = result {
            drop(state);
            shared.log(&error);
            return (shared.lock(), None);
        }
    }
    (state, Some(blocked))
}

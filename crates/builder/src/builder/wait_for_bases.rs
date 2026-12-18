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
    let layers = state.queue.waiting_layers(runner);
    if layers.is_empty() {
        return (state, Some(Blocked::new()));
    }
    drop(state);
    let dir = &shared.options.state_dir;
    let checks: Vec<_> = layers.iter().filter_map(|(root, base, folder)| {
        let record = project_layer_of(dir, Path::new(root))?;
        if record.kind != ProjectKind::Overlay {
            return None;
        }
        let key = HoldKey { root: root.clone(), folder: folder.clone() };
        let kind = unfinished_base(dir, &(base.clone(), folder.clone()));
        Some((key, base.clone(), kind))
    }).collect();
    let mut state = shared.lock();
    if state.stopping || state.queue.waiting_layers(runner) != layers {
        return (state, None);
    }
    let mut blocked = Blocked::new();
    for (key, root, kind) in checks {
        if state.dropping.contains(&key) {
            blocked.insert((root, key.folder));
            continue;
        }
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
        if !request_base(&mut state.base_requests, key, &base, underway) {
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

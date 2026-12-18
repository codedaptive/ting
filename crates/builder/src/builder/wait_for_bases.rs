use std::collections::HashSet;
use std::path::Path;
use std::sync::MutexGuard;

use super::hold_key::HoldKey;
use super::hold_phase::HoldPhase;
use super::queue_cold_build::enqueue_cold_build;
use super::queue_open::queue_open;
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
        let base = HoldKey { root, folder: key.folder.clone() };
        if state.dropping.contains(&key) {
            blocked.insert((base.root, base.folder));
            continue;
        }
        match wait_on_base(&mut state, key, &base, kind, busy) {
            Ok(Wait::Ready) => continue,
            Ok(Wait::Blocked) => {}
            Ok(Wait::Queued) => shared.notify(),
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

enum Wait {
    Ready,
    Blocked,
    Queued,
}

fn wait_on_base(
    state: &mut ServiceState,
    key: HoldKey,
    base: &HoldKey,
    kind: Option<ProjectKind>,
    busy: bool,
) -> Result<Wait, String> {
    let underway = state.queue.find_queued(|job| {
        if job.root != base.root || job.folder != base.folder {
            return false;
        }
        busy || job.kind.is_cold() || job.kind == JobKind::Seed
            || (job.kind == JobKind::Open
                && (kind == Some(ProjectKind::Overlay) || state.queue.on_overlay(&job.id)))
    }).is_some();
    if !busy {
        state.base_moving.remove(&key);
        if kind.is_none() && !underway {
            state.base_requests.remove(&key);
            return Ok(Wait::Ready);
        }
    }
    let claimed = state.building.contains(base);
    if !request_base(&mut state.base_requests, key, base, underway, claimed, busy) {
        return Ok(Wait::Blocked);
    }
    match kind {
        Some(ProjectKind::Overlay) => request_layer_build(state, base)?,
        Some(ProjectKind::Index) => {
            enqueue_cold_build(state, base, false).map_err(|error| error.message().to_owned())?;
        }
        None => match state.holds.get(base).map(|hold| &hold.phase) {
            None | Some(HoldPhase::Failed(_)) => { queue_open(state, base)?; }
            Some(HoldPhase::Held) => {
                state.queue.enqueue(JobKind::CatchUp, &base.root, base.folder.as_deref(), &[])
                    .map_err(|error| error.to_string())?;
            }
            _ => return Ok(Wait::Blocked),
        },
    }
    Ok(Wait::Queued)
}

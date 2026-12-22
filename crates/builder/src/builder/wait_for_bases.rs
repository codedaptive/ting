use std::collections::HashSet;
use std::path::Path;

use super::base_wait::Wait;
use super::gone_below::gone_below;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::service_state::ServiceState;
use super::state_guard::StateGuard;
use super::unfinished_base::unfinished_base;
use super::wait_on_base::wait_on_base;
use crate::registry::{project_layer_of, ProjectKind};
use crate::Runner;

type Blocked = HashSet<(String, Option<String>)>;

pub(super) fn wait_for_bases<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    runner: &Runner,
) -> (StateGuard<'a>, Option<Blocked>) {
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
        let gone = gone_below(dir, Path::new(root)).is_some();
        let busy = !gone && moving.contains(&key)
            && super::base_moving::base_moving(dir, Path::new(&record.base), folder.as_deref());
        let kind = if gone || busy { None } else { unfinished_base(dir, &(base.clone(), folder.clone())) };
        Some((key, base.clone(), kind, busy, gone))
    }).collect();
    let mut state = shared.lock();
    if state.stopping || waiting(&state) != layers {
        return (state, None);
    }
    let mut blocked = Blocked::new();
    for (key, root, kind, busy, gone) in checks {
        if gone {
            state.base_moving.remove(&key);
            state.base_requests.remove(&key);
            continue;
        }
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

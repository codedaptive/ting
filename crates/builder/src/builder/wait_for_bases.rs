use std::collections::HashSet;
use std::path::Path;

use super::base_wait::Wait;
use super::hold_key::HoldKey;
use super::service_shared::ServiceShared;
use super::state_guard::StateGuard;
use super::unfinished_base::unfinished_base;
use super::wait_on_base::wait_on_base;
use crate::registry::{project_layer_of, ProjectKind};
use crate::Runner;
use crate::queue::BaseNeed;

type Blocked = HashSet<(String, Option<String>)>;

pub(super) fn wait_for_bases<'a>(
    shared: &'a ServiceShared,
    state: StateGuard<'a>,
    runner: &Runner,
) -> (StateGuard<'a>, Option<Blocked>) {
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
        let (kind, ready) = match unfinished_base(dir, &(base.clone(), folder.clone())) {
            Some(BaseNeed::Build(kind)) => (Some(kind), false),
            Some(BaseNeed::Revision) => (None, false),
            None => (None, true),
        };
        Some((key, base.clone(), kind, ready))
    }).collect();
    let mut state = shared.lock();
    if state.stopping || state.queue.waiting_layers(runner) != layers {
        return (state, None);
    }
    let mut blocked = Blocked::new();
    for (key, root, kind, ready) in checks {
        let base = HoldKey { root, folder: key.folder.clone() };
        match wait_on_base(&mut state, key, &base, kind, ready) {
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

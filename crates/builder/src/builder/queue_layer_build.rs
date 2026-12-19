use std::path::Path;

use super::hold_key::HoldKey;
use super::request_layer_build::request_layer_build;
use super::service_shared::ServiceShared;
use crate::JobKind;

pub(super) fn queue_layer_build(shared: &ServiceShared, root: &Path, key: &HoldKey) -> bool {
    let dir = &shared.options.state_dir;
    let finished = super::layer_finished::layer_finished(dir, root, key.folder.as_deref());
    let mut state = shared.lock();
    let mut current = key.clone();
    while let Some(base) = state.base_requests.remove(&current) {
        current = base;
    }
    if finished && !state.layer_failures.contains_key(key) {
        return false;
    }
    let queued = state.queue.find_queued(|job| {
        super::opens_hold::opens_hold(job, key)
            && !state.cancelled(&job.id)
            && (job.kind != JobKind::Open || state.holds.get(key).is_some_and(|hold| !hold.closed))
    }).is_some();
    if !queued {
        let requested = request_layer_build(&mut state, key);
        drop(state);
        if let Err(error) = requested {
            shared.log(&format!("could not queue the open of {}: {error}", key.root));
        }
    }
    shared.notify();
    true
}
